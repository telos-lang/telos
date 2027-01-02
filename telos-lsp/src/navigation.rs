//! Standalone LSP navigation, outline, folding, selection-range, and
//! safe-rename helpers.
//!
//! These functions are pure over `(&SemanticSnapshot, &DocumentSnapshot, ...)`
//! so `backend.rs` handlers stay thin and every invariant is unit-testable
//! without spawning an LSP server.

use std::collections::BTreeSet;

use telos_ast::ast::{BehaviorMember, ClassMember, Expr, ImplMember, MemberBody, Pattern, Statement, TraitMember};
use telos_common::range::SourceRange;
use telos_modules::{ModuleId, ProjectIdentity};
use telos_semantic::SemanticSnapshot;
use telos_semantic::identity::{CallableId, DeclarationId, DispatchEntryId, SemanticTargetId, SourceOwner, SourceSiteId};
use telos_semantic::source_index::OccurrenceRole;
use telos_semantic::types::TypeId;
use telos_semantic::types::relation::TypeHierarchy;
use telos_semantic::types::store::{TypeData, TypeStore};
use tower_lsp::lsp_types::{
    DocumentHighlight, DocumentHighlightKind, DocumentSymbol, FoldingRange, FoldingRangeKind, Location, Position, Range, SelectionRange, SymbolKind,
};

use crate::documents::DocumentSnapshot;
use crate::line_index::LineIndex;

/// Ensures `selection_range` is strictly contained within `range` per the LSP
/// specification (`selectionRange` MUST be contained in `range`).
fn clamp_selection_range(outer: Range, inner: Range) -> Range {
    let start = if (inner.start.line, inner.start.character) < (outer.start.line, outer.start.character) {
        outer.start
    } else if (inner.start.line, inner.start.character) > (outer.end.line, outer.end.character) {
        outer.end
    } else {
        inner.start
    };
    let end = if (inner.end.line, inner.end.character) > (outer.end.line, outer.end.character) {
        outer.end
    } else if (inner.end.line, inner.end.character) < (start.line, start.character) {
        start
    } else {
        inner.end
    };
    Range { start, end }
}

#[allow(deprecated)]
fn make_symbol(
    line_index: &LineIndex,
    name: String,
    kind: SymbolKind,
    full_range: SourceRange,
    name_range: SourceRange,
    children: Option<Vec<DocumentSymbol>>,
) -> DocumentSymbol {
    let range = line_index.range(full_range.start..full_range.end);
    let selection_range = clamp_selection_range(range, line_index.range(name_range.start..name_range.end));
    DocumentSymbol {
        name,
        detail: None,
        kind,
        tags: None,
        deprecated: None,
        range,
        selection_range,
        children,
    }
}

/// Computes hierarchical Tier-1 AST-backed `DocumentSymbol[]` for `doc`.
///
/// Always satisfies the LSP invariant `selection_range ⊆ range`.
#[allow(deprecated)]
pub fn document_symbols(doc: &DocumentSnapshot) -> Vec<DocumentSymbol> {
    let mut symbols = Vec::new();
    for statement in &doc.parse.program.statements {
        match statement {
            Statement::Class(class_def) => {
                let mut children = Vec::new();
                for member in &class_def.members {
                    match member {
                        ClassMember::Initializer(init) => {
                            let label = match &init.factory {
                                telos_ast::ast::InitializerFactorySyntax::Primary { .. } => "init".to_string(),
                                telos_ast::ast::InitializerFactorySyntax::Named { name, .. } => format!("init {name}"),
                            };
                            children.push(make_symbol(&doc.line_index, label, SymbolKind::CONSTRUCTOR, init.range, init.init_range, None));
                        }
                        ClassMember::Method(m) => {
                            children.push(make_symbol(&doc.line_index, m.name.clone(), SymbolKind::METHOD, m.range, m.name_range, None));
                        }
                        ClassMember::Getter(g) => {
                            children.push(make_symbol(&doc.line_index, g.name.clone(), SymbolKind::PROPERTY, g.range, g.name_range, None));
                        }
                        ClassMember::Setter(s) => {
                            children.push(make_symbol(
                                &doc.line_index,
                                format!("{}=", s.name),
                                SymbolKind::PROPERTY,
                                s.range,
                                s.name_range,
                                None,
                            ));
                        }
                        ClassMember::Field(f) => {
                            children.push(make_symbol(&doc.line_index, f.name.clone(), SymbolKind::FIELD, f.range, f.name_range, None));
                        }
                        ClassMember::StoredProperty(p) => {
                            children.push(make_symbol(&doc.line_index, p.name.clone(), SymbolKind::PROPERTY, p.range, p.name_range, None));
                        }
                        ClassMember::Delegation(d) => {
                            children.push(make_symbol(&doc.line_index, d.name.clone(), SymbolKind::PROPERTY, d.range, d.name_range, None));
                        }
                        ClassMember::Index(i) => {
                            children.push(make_symbol(&doc.line_index, "[]".to_string(), SymbolKind::METHOD, i.range, i.name_range, None));
                        }
                        ClassMember::TypeMember(tm) => {
                            let (name, range) = match &tm.selector {
                                telos_ast::ast::TypeMemberSelectorSyntax::Named { name, range } => (name.clone(), *range),
                                telos_ast::ast::TypeMemberSelectorSyntax::Subscript { range } => ("[]".to_string(), *range),
                            };
                            children.push(make_symbol(&doc.line_index, name, SymbolKind::PROPERTY, tm.range, range, None));
                        }
                    }
                }
                symbols.push(make_symbol(
                    &doc.line_index,
                    class_def.name.clone(),
                    SymbolKind::CLASS,
                    class_def.range,
                    class_def.name_range,
                    (!children.is_empty()).then_some(children),
                ));
            }
            Statement::Data(data_def) => {
                let kind = if data_def.is_sum() || data_def.domain_facade {
                    SymbolKind::ENUM
                } else {
                    SymbolKind::STRUCT
                };
                let mut children = Vec::new();
                if let telos_ast::ast::AlgebraicShapeSyntax::Sum(sum) = &data_def.shape {
                    for variant in &sum.cases {
                        children.push(make_symbol(
                            &doc.line_index,
                            variant.name.clone(),
                            SymbolKind::ENUM_MEMBER,
                            variant.range,
                            variant.name_range,
                            None,
                        ));
                    }
                }
                if let Some(components) = data_def.components() {
                    for component in components {
                        children.push(make_symbol(
                            &doc.line_index,
                            component.local_name.clone(),
                            SymbolKind::FIELD,
                            component.range,
                            component.name_range,
                            None,
                        ));
                    }
                }
                symbols.push(make_symbol(
                    &doc.line_index,
                    data_def.name.clone(),
                    kind,
                    data_def.range,
                    data_def.name_range,
                    (!children.is_empty()).then_some(children),
                ));
            }
            Statement::Trait(trait_def) => {
                let mut children = Vec::new();
                for member in &trait_def.members {
                    if let Some(behavior) = member.behavior() {
                        let kind = match behavior {
                            BehaviorMember::Method(_) | BehaviorMember::Index(_) => SymbolKind::METHOD,
                            BehaviorMember::Getter(_) | BehaviorMember::Setter(_) => SymbolKind::PROPERTY,
                        };
                        children.push(make_symbol(
                            &doc.line_index,
                            behavior.name().to_string(),
                            kind,
                            behavior.range(),
                            behavior.name_range(),
                            None,
                        ));
                    } else if let TraitMember::Property(prop) = member {
                        children.push(make_symbol(
                            &doc.line_index,
                            prop.name.clone(),
                            SymbolKind::PROPERTY,
                            prop.range,
                            prop.name_range,
                            None,
                        ));
                    }
                }
                symbols.push(make_symbol(
                    &doc.line_index,
                    trait_def.name.clone(),
                    SymbolKind::INTERFACE,
                    trait_def.range,
                    trait_def.name_range,
                    (!children.is_empty()).then_some(children),
                ));
            }
            Statement::Protocol(protocol_def) => {
                symbols.push(make_symbol(
                    &doc.line_index,
                    protocol_def.name.clone(),
                    SymbolKind::INTERFACE,
                    protocol_def.range,
                    protocol_def.name_range,
                    None,
                ));
            }
            Statement::Impl(impl_def) => {
                let mut children = Vec::new();
                for member in &impl_def.members {
                    match member {
                        ImplMember::AssociatedTypeBinding(binding) => {
                            children.push(make_symbol(
                                &doc.line_index,
                                binding.name.clone(),
                                SymbolKind::TYPE_PARAMETER,
                                binding.range,
                                binding.name_range,
                                None,
                            ));
                        }
                        other => {
                            if let Some(behavior) = other.behavior() {
                                let kind = match behavior {
                                    BehaviorMember::Method(_) | BehaviorMember::Index(_) => SymbolKind::METHOD,
                                    BehaviorMember::Getter(_) | BehaviorMember::Setter(_) => SymbolKind::PROPERTY,
                                };
                                children.push(make_symbol(
                                    &doc.line_index,
                                    behavior.name().to_string(),
                                    kind,
                                    behavior.range(),
                                    behavior.name_range(),
                                    None,
                                ));
                            }
                        }
                    }
                }
                let label = format!(
                    "impl {}",
                    doc.text.get(impl_def.target.range.start..impl_def.target.range.end).unwrap_or("…").trim()
                );
                symbols.push(make_symbol(
                    &doc.line_index,
                    label,
                    SymbolKind::NAMESPACE,
                    impl_def.range,
                    impl_def.target.range,
                    (!children.is_empty()).then_some(children),
                ));
            }
            Statement::Function(function) => {
                symbols.push(make_symbol(
                    &doc.line_index,
                    function.behavior.name().to_string(),
                    SymbolKind::FUNCTION,
                    function.range(),
                    function.behavior.name_range(),
                    None,
                ));
            }
            Statement::TypeAlias(alias) | Statement::TypeDefinition(alias) => {
                symbols.push(make_symbol(
                    &doc.line_index,
                    alias.name.clone(),
                    SymbolKind::TYPE_PARAMETER,
                    alias.range,
                    alias.name_range,
                    None,
                ));
            }
            Statement::Let(binding) => {
                let kind = if matches!(binding.kind, telos_ast::ast::BindingKind::Const) {
                    SymbolKind::CONSTANT
                } else {
                    SymbolKind::VARIABLE
                };
                if let Pattern::Name { name, range } = &binding.pattern {
                    symbols.push(make_symbol(&doc.line_index, name.clone(), kind, binding.range, *range, None));
                }
            }
            _ => {}
        }
    }
    symbols
}

/// Unwraps a canonical `TypeId` into all nominal `DeclarationId` targets
/// reachable through generic arguments, unions, and intersections.
fn collect_nominal_declarations(store: &TypeStore, ty: TypeId, visited: &mut BTreeSet<TypeId>, out: &mut Vec<DeclarationId>) {
    if !visited.insert(ty) {
        return;
    }
    match store.get(ty) {
        TypeData::Nominal { declaration, .. } | TypeData::ClassObject { declaration } => {
            if !out.contains(declaration) {
                out.push(declaration.clone());
            }
        }
        TypeData::Applied { origin, arguments } => {
            collect_nominal_declarations(store, *origin, visited, out);
            for arg in arguments.iter() {
                if let telos_semantic::types::store::StaticArgument::Term(inner) = arg {
                    collect_nominal_declarations(store, *inner, visited, out);
                }
            }
        }
        TypeData::StaticApplication { definition, arguments, .. } => {
            if !out.contains(definition) {
                out.push(definition.clone());
            }
            for arg in arguments.iter() {
                if let telos_semantic::types::store::StaticArgument::Term(inner) = arg {
                    collect_nominal_declarations(store, *inner, visited, out);
                }
            }
        }
        TypeData::Union(members) | TypeData::Intersection(members) => {
            for member in members.iter() {
                collect_nominal_declarations(store, *member, visited, out);
            }
        }
        _ => {}
    }
}

/// Multi-target `textDocument/typeDefinition` (Gleam pattern): unwraps generic
/// type arguments and union members (e.g. `Result<Bool, CliError>` ->
/// `[Result, Bool, CliError]`).
pub fn type_definition_targets(snapshot: &SemanticSnapshot, module: &ModuleId, offset: usize) -> Vec<SemanticTargetId> {
    let site_view = snapshot.semantic_site_at(module, offset);
    let Some(formal_ref) = site_view.formal else {
        return Vec::new();
    };
    let mut visited = BTreeSet::new();
    let mut decls = Vec::new();
    if let Some(ty) = formal_type_for_ref(snapshot, &formal_ref.fact) {
        collect_nominal_declarations(&snapshot.store, ty, &mut visited, &mut decls);
    }
    decls.into_iter().map(SemanticTargetId::Declaration).collect()
}

fn formal_type_for_ref(snapshot: &SemanticSnapshot, fact: &telos_semantic::presentation::FormalFactRef) -> Option<TypeId> {
    match fact {
        telos_semantic::presentation::FormalFactRef::Expression { callable, expression } => {
            let analysis = snapshot.callable_analyses.get(callable)?;
            let expr = analysis.expressions.get(expression)?;
            expr.knowledge.ty()
        }
        telos_semantic::presentation::FormalFactRef::Binding { callable, binding } => {
            let analysis = snapshot.callable_analyses.get(callable)?;
            let state = analysis.bindings.get(binding)?;
            state.current.ty()
        }
        telos_semantic::presentation::FormalFactRef::Callable(_) => None,
    }
}

/// Computes `textDocument/implementation` locations for traits, classes,
/// and multi-arm typed routes.
pub fn implementation_locations<F>(snapshot: &SemanticSnapshot, target: &SemanticTargetId, map_site: F) -> Vec<Location>
where
    F: FnMut(&SourceSiteId) -> Option<Location>,
{
    let mut sites = Vec::new();
    match target {
        SemanticTargetId::Declaration(decl) => {
            // 1. Subclasses of a class declaration recorded in the direct superclass map.
            for candidate in snapshot.hierarchy.superclasses.keys() {
                if candidate != decl && snapshot.hierarchy.is_subclass(candidate, decl) {
                    sites.extend(
                        snapshot
                            .editor()
                            .definition_sites(&SemanticTargetId::Declaration(candidate.clone()))
                            .iter()
                            .cloned(),
                    );
                }
            }
            // 2. Conformance impls targeting a trait declaration.
            for (_, contribution) in snapshot.conformance_index.iter() {
                if &contribution.trait_ref.declaration == decl {
                    let target_decl = contribution.target.declaration();
                    sites.extend(
                        snapshot
                            .editor()
                            .definition_sites(&SemanticTargetId::Declaration(target_decl.clone()))
                            .iter()
                            .cloned(),
                    );
                }
            }
        }
        SemanticTargetId::Callable(callable) => {
            // Typed route arms when a multi-arm module-function entry exists.
            let entry = DispatchEntryId::new(callable.owner.clone(), callable.selector.clone(), callable.side);
            if let Some(route_set) = snapshot.module_routes.get(&entry) {
                for arm in route_set.arms.iter() {
                    let arm_target = SemanticTargetId::Callable(arm.source_callable.clone());
                    sites.extend(snapshot.editor().definition_sites(&arm_target).iter().cloned());
                }
            }
        }
        _ => {}
    }
    sites.sort();
    sites.dedup();
    sites.iter().filter_map(map_site).collect()
}

/// Resolves route-aware definition targets for a call site. Returns all
/// canonical arm callables in specificity order when `fallback` belongs to a
/// multi-arm route entry; falls back to `vec![fallback.clone()]` otherwise.
/// (Per-call `RouteApplication` narrowing can plug in once persisted on
/// `CallableAnalysis`.)
pub fn route_aware_definition_targets(snapshot: &SemanticSnapshot, _module: &ModuleId, _offset: usize, fallback: &SemanticTargetId) -> Vec<SemanticTargetId> {
    if let SemanticTargetId::Callable(target_callable) = fallback {
        let entry = DispatchEntryId::new(target_callable.owner.clone(), target_callable.selector.clone(), target_callable.side);
        if let Some(route_set) = snapshot.module_routes.get(&entry) {
            let targets = route_set
                .arms
                .iter()
                .map(|arm| SemanticTargetId::Callable(arm.source_callable.clone()))
                .collect::<Vec<_>>();
            if !targets.is_empty() {
                return targets;
            }
        }
    }
    vec![fallback.clone()]
}

/// Computes same-document `textDocument/documentHighlight` entries for the
/// symbol under `offset`, distinguishing `WRITE` from `READ` occurrences.
pub fn document_highlights(snapshot: &SemanticSnapshot, doc: &DocumentSnapshot, module: &ModuleId, offset: usize) -> Vec<DocumentHighlight> {
    let Some(target) = snapshot.editor().target_at(module, offset) else {
        return Vec::new();
    };
    let Some(module_index) = snapshot.source_index.module(module) else {
        return Vec::new();
    };
    let mut highlights = Vec::new();
    let mut seen = BTreeSet::new();

    for def_site in snapshot.editor().definition_sites(&target) {
        if let Some(source_site) = module_index.structure.site(def_site) {
            let key = (source_site.range.start, source_site.range.end);
            if seen.insert(key) {
                highlights.push(DocumentHighlight {
                    range: doc.line_index.range(source_site.range.start..source_site.range.end),
                    kind: Some(DocumentHighlightKind::WRITE),
                });
            }
        }
    }
    for ref_site in snapshot.editor().default_reference_sites(&target) {
        if let Some(source_site) = module_index.structure.site(ref_site) {
            let key = (source_site.range.start, source_site.range.end);
            if seen.insert(key) {
                let is_write = module_index
                    .occurrences
                    .occurrence_for_site(ref_site)
                    .is_some_and(|occ| matches!(occ.role, OccurrenceRole::Write | OccurrenceRole::Declaration));
                highlights.push(DocumentHighlight {
                    range: doc.line_index.range(source_site.range.start..source_site.range.end),
                    kind: Some(if is_write {
                        DocumentHighlightKind::WRITE
                    } else {
                        DocumentHighlightKind::READ
                    }),
                });
            }
        }
    }
    highlights.sort_by_key(|h| (h.range.start.line, h.range.start.character));
    highlights
}

/// Computes `textDocument/foldingRange` entries for declarations, control
/// blocks, contiguous `import`/`from` runs, and comment blocks.
pub fn folding_ranges(doc: &DocumentSnapshot) -> Vec<FoldingRange> {
    let mut ranges = Vec::new();
    let push_span = |out: &mut Vec<FoldingRange>, span: SourceRange, kind: Option<FoldingRangeKind>| {
        let start = doc.line_index.position(span.start).line;
        let end = doc.line_index.position(span.end).line;
        if end > start {
            out.push(FoldingRange {
                start_line: start,
                start_character: None,
                end_line: end,
                end_character: None,
                kind,
                collapsed_text: None,
            });
        }
    };

    // 1. Contiguous import runs.
    let dep_range = |dep: &telos_ast::ast::DependencyDecl| match dep {
        telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Module(m)) => m.range,
        telos_ast::ast::DependencyDecl::Import(telos_ast::ast::ImportDecl::Selective(s)) => s.range,
        telos_ast::ast::DependencyDecl::ReExport(r) => r.range,
        telos_ast::ast::DependencyDecl::Expose(e) => e.range,
    };
    let deps = &doc.parse.program.preamble.dependencies;
    if !deps.is_empty() {
        let mut run_start = doc.line_index.position(dep_range(&deps[0]).start).line;
        let mut run_end = doc.line_index.position(dep_range(&deps[0]).end).line;
        for dep in &deps[1..] {
            let start = doc.line_index.position(dep_range(dep).start).line;
            let end = doc.line_index.position(dep_range(dep).end).line;
            if start <= run_end + 1 {
                run_end = run_end.max(end);
            } else {
                if run_end > run_start {
                    ranges.push(FoldingRange {
                        start_line: run_start,
                        start_character: None,
                        end_line: run_end,
                        end_character: None,
                        kind: Some(FoldingRangeKind::Imports),
                        collapsed_text: None,
                    });
                }
                run_start = start;
                run_end = end;
            }
        }
        if run_end > run_start {
            ranges.push(FoldingRange {
                start_line: run_start,
                start_character: None,
                end_line: run_end,
                end_character: None,
                kind: Some(FoldingRangeKind::Imports),
                collapsed_text: None,
            });
        }
    }

    // 2. Contiguous line comments (`//`, `///`, `//!`) and block comments (`/* */`).
    collect_comment_folding_ranges(&doc.text, &mut ranges);

    // 3. Multi-line declarations and bodies.
    collect_statement_folding_ranges(&doc.parse.program.statements, &push_span);

    // 4. Multi-line `{ ... }` blocks so classes/bodies fold even when AST recovery is partial.
    {
        let mut stack: Vec<u32> = Vec::new();
        for token in telos_ast::lexer::Lexer::new(&doc.text) {
            let Ok((start, tok, _end)) = token else { continue };
            match tok {
                telos_ast::token::Token::LBrace => stack.push(doc.line_index.position(start).line),
                telos_ast::token::Token::RBrace => {
                    if let Some(open_line) = stack.pop() {
                        let close_line = doc.line_index.position(start).line;
                        if close_line > open_line {
                            ranges.push(FoldingRange {
                                start_line: open_line,
                                start_character: None,
                                end_line: close_line,
                                end_character: None,
                                kind: Some(FoldingRangeKind::Region),
                                collapsed_text: None,
                            });
                        }
                    }
                }
                _ => {}
            }
        }
    }

    ranges.sort_by_key(|r| (r.start_line, r.end_line));
    ranges.dedup_by(|a, b| a.start_line == b.start_line && a.end_line == b.end_line && a.kind == b.kind);
    ranges
}

fn collect_comment_folding_ranges(text: &str, out: &mut Vec<FoldingRange>) {
    let mut comment_start: Option<u32> = None;
    let mut comment_end: u32 = 0;
    let mut block_comment_start: Option<u32> = None;
    for (line_idx, line) in text.lines().enumerate() {
        let line_no = line_idx as u32;
        let trimmed = line.trim_start();
        if let Some(start) = block_comment_start {
            if trimmed.contains("*/") {
                if line_no > start {
                    out.push(FoldingRange {
                        start_line: start,
                        start_character: None,
                        end_line: line_no,
                        end_character: None,
                        kind: Some(FoldingRangeKind::Comment),
                        collapsed_text: None,
                    });
                }
                block_comment_start = None;
            }
            continue;
        }
        if trimmed.starts_with("/*") {
            if !trimmed.contains("*/") {
                block_comment_start = Some(line_no);
            }
            continue;
        }
        if trimmed.starts_with("//") {
            if comment_start.is_none() {
                comment_start = Some(line_no);
            }
            comment_end = line_no;
        } else if let Some(start) = comment_start.take() {
            if comment_end > start {
                out.push(FoldingRange {
                    start_line: start,
                    start_character: None,
                    end_line: comment_end,
                    end_character: None,
                    kind: Some(FoldingRangeKind::Comment),
                    collapsed_text: None,
                });
            }
        }
    }
    if let Some(start) = comment_start {
        if comment_end > start {
            out.push(FoldingRange {
                start_line: start,
                start_character: None,
                end_line: comment_end,
                end_character: None,
                kind: Some(FoldingRangeKind::Comment),
                collapsed_text: None,
            });
        }
    }
}

fn collect_statement_folding_ranges(statements: &[Statement], push: &impl Fn(&mut Vec<FoldingRange>, SourceRange, Option<FoldingRangeKind>)) {
    let mut out = Vec::new();
    for stmt in statements {
        let range = statement_span(stmt);
        push(&mut out, range, None);
        match stmt {
            Statement::Class(class_def) => {
                for member in &class_def.members {
                    push(&mut out, member.range(), None);
                    if let Some(MemberBody::Block(body)) = class_member_body(member) {
                        collect_statement_folding_ranges(body, push);
                    }
                }
            }
            Statement::Function(function) => {
                if let MemberBody::Block(body) = function.behavior.body() {
                    collect_statement_folding_ranges(body, push);
                }
            }
            Statement::Trait(trait_def) => {
                for member in &trait_def.members {
                    if let Some(behavior) = member.behavior() {
                        push(&mut out, behavior.range(), None);
                        if let MemberBody::Block(body) = behavior.body() {
                            collect_statement_folding_ranges(body, push);
                        }
                    }
                }
            }
            Statement::Impl(impl_def) => {
                for member in &impl_def.members {
                    if let Some(behavior) = member.behavior() {
                        push(&mut out, behavior.range(), None);
                        if let MemberBody::Block(body) = behavior.body() {
                            collect_statement_folding_ranges(body, push);
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

/// Computes linked `SelectionRange` chains from innermost token/expression
/// outward to statement, block, member, declaration, and full document.
pub fn selection_ranges(doc: &DocumentSnapshot, positions: Vec<Position>) -> Vec<SelectionRange> {
    let full_range = doc.line_index.range(0..doc.text.len());
    positions
        .into_iter()
        .map(|pos| {
            let offset = doc.line_index.offset(pos);
            let mut spans: Vec<SourceRange> = Vec::new();
            collect_enclosing_spans(&doc.parse.program.statements, offset, &mut spans);
            spans.push(SourceRange::new(0, doc.text.len()));
            // Sort strictly widest-first so we can fold into a nested chain from root inward.
            spans.sort_by_key(|a| std::cmp::Reverse(a.len()));
            spans.dedup();
            let mut current: Option<SelectionRange> = None;
            for span in spans {
                let range = doc.line_index.range(span.start..span.end);
                if let Some(prev) = &current {
                    if prev.range == range {
                        continue;
                    }
                }
                current = Some(SelectionRange {
                    range,
                    parent: current.map(Box::new),
                });
            }
            current.unwrap_or(SelectionRange {
                range: full_range,
                parent: None,
            })
        })
        .collect()
}

fn collect_enclosing_spans(statements: &[Statement], offset: usize, out: &mut Vec<SourceRange>) {
    for stmt in statements {
        let stmt_range = statement_span(stmt);
        if !contains_offset(stmt_range, offset) {
            continue;
        }
        out.push(stmt_range);
        match stmt {
            Statement::Class(class_def) => {
                for member in &class_def.members {
                    let m_range = member.range();
                    if contains_offset(m_range, offset) {
                        out.push(m_range);
                        if let Some(body) = class_member_body(member) {
                            collect_body_enclosing_spans(body, offset, out);
                        }
                    }
                }
            }
            Statement::Function(function) => {
                collect_body_enclosing_spans(function.behavior.body(), offset, out);
            }
            Statement::Trait(trait_def) => {
                for member in &trait_def.members {
                    if let Some(behavior) = member.behavior() {
                        if contains_offset(behavior.range(), offset) {
                            out.push(behavior.range());
                            collect_body_enclosing_spans(behavior.body(), offset, out);
                        }
                    }
                }
            }
            Statement::Impl(impl_def) => {
                for member in &impl_def.members {
                    if let Some(behavior) = member.behavior() {
                        if contains_offset(behavior.range(), offset) {
                            out.push(behavior.range());
                            collect_body_enclosing_spans(behavior.body(), offset, out);
                        }
                    }
                }
            }
            Statement::Let(binding) => {
                if let Some(value) = &binding.value {
                    collect_expr_enclosing_spans(value, offset, out);
                }
            }
            Statement::Return(ret) => {
                if let Some(value) = &ret.value {
                    collect_expr_enclosing_spans(value, offset, out);
                }
            }
            Statement::Expr { expr, .. } | Statement::Throw { expr, .. } => {
                collect_expr_enclosing_spans(expr, offset, out);
            }
            Statement::For(for_stmt) => {
                collect_expr_enclosing_spans(&for_stmt.body, offset, out);
            }
            _ => {}
        }
    }
}

fn collect_body_enclosing_spans(body: &MemberBody, offset: usize, out: &mut Vec<SourceRange>) {
    match body {
        MemberBody::Block(statements) => collect_enclosing_spans(statements, offset, out),
        MemberBody::Expression(expr) => collect_expr_enclosing_spans(expr, offset, out),
        MemberBody::Declaration => {}
    }
}

fn collect_expr_enclosing_spans(expr: &Expr, offset: usize, out: &mut Vec<SourceRange>) {
    let range = expr.range();
    if !contains_offset(range, offset) {
        return;
    }
    out.push(range);
    match expr {
        Expr::Block(block) => collect_enclosing_spans(&block.body, offset, out),
        Expr::LexicalBlock(block) => collect_enclosing_spans(&block.body, offset, out),
        Expr::If(if_expr) => {
            collect_expr_enclosing_spans(&if_expr.condition, offset, out);
            collect_expr_enclosing_spans(&if_expr.then_branch, offset, out);
            if let Some(else_branch) = &if_expr.else_branch {
                collect_expr_enclosing_spans(else_branch, offset, out);
            }
        }
        Expr::Match(match_expr) => {
            collect_expr_enclosing_spans(&match_expr.value, offset, out);
            for arm in &match_expr.arms {
                match &arm.branch {
                    telos_ast::ast::MatchArmBody::Expression(e) => collect_expr_enclosing_spans(e, offset, out),
                    telos_ast::ast::MatchArmBody::Block(b) => collect_enclosing_spans(&b.body, offset, out),
                }
            }
        }
        Expr::Binary(b) => {
            collect_expr_enclosing_spans(&b.left, offset, out);
            collect_expr_enclosing_spans(&b.right, offset, out);
        }
        Expr::MethodCall(call) => {
            collect_expr_enclosing_spans(&call.object, offset, out);
        }
        Expr::GetProperty(prop) => collect_expr_enclosing_spans(&prop.object, offset, out),
        _ => {}
    }
}

fn class_member_body(member: &ClassMember) -> Option<&MemberBody> {
    match member {
        ClassMember::Method(m) => Some(&m.body),
        ClassMember::Getter(g) => Some(&g.body),
        ClassMember::Setter(s) => Some(&s.body),
        ClassMember::Initializer(i) => Some(&i.body),
        ClassMember::Index(i) => Some(&i.body),
        _ => None,
    }
}

fn contains_offset(range: SourceRange, offset: usize) -> bool {
    offset >= range.start && offset <= range.end
}

#[allow(deprecated)]
fn statement_span(stmt: &Statement) -> SourceRange {
    match stmt {
        Statement::Class(c) => c.range,
        Statement::Function(f) => f.range(),
        Statement::Data(d) => d.range,
        Statement::Trait(t) => t.range,
        Statement::Protocol(p) => p.range,
        Statement::Impl(i) => i.range,
        Statement::TypeAlias(a) | Statement::TypeDefinition(a) => a.range,
        Statement::Let(l) => l.range,
        Statement::Return(r) => r.range,
        Statement::For(f) => f.range,
        Statement::Expr { range, .. }
        | Statement::Throw { range, .. }
        | Statement::Break { range }
        | Statement::Continue { range }
        | Statement::Semicolon { range } => *range,
        Statement::Export(e) => e.range,
    }
}

/// Reason a safe rename request was rejected.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RenameSafetyError {
    /// Target belongs to the canonical Universe (read-only).
    UniverseTarget,
    /// Target has multiple disjoint definition sites.
    MultipleDefinitions(usize),
}

/// Validates that `target` is safe to rename: rejects Universe targets and
/// targets with multiple disjoint definition sites.
pub fn validate_rename_target(snapshot: &SemanticSnapshot, target: &SemanticTargetId) -> Result<Vec<SourceSiteId>, RenameSafetyError> {
    let defs = snapshot.editor().definition_sites(target).to_vec();
    if defs.len() > 1 {
        return Err(RenameSafetyError::MultipleDefinitions(defs.len()));
    }
    for site in &defs {
        let module = match &site.owner {
            SourceOwner::Module(m) => m,
            SourceOwner::Callable(c) => c.owner.module(),
        };
        if module.project == ProjectIdentity::Universe || telos_modules::universe_module_uri(module).is_some() {
            return Err(RenameSafetyError::UniverseTarget);
        }
    }
    Ok(defs)
}

/// Returns the paired getter/setter `CallableId` if `callable` is a getter
/// `foo` or setter `foo=(_ v: T)` on the same owner/side.
pub fn paired_accessor_callable(snapshot: &SemanticSnapshot, callable: &CallableId) -> Option<CallableId> {
    let name = callable.selector.name()?;
    let paired_selector = match callable.selector.kind {
        telos_common::selector::SelectorKind::Getter => telos_common::selector::Selector::setter(name).ok()?,
        telos_common::selector::SelectorKind::Setter => telos_common::selector::Selector::getter(name).ok()?,
        _ => return None,
    };
    let candidate = CallableId {
        owner: callable.owner.clone(),
        selector: paired_selector,
        side: callable.side,
        local: callable.local,
    };
    (!snapshot.editor().definition_sites(&SemanticTargetId::Callable(candidate.clone())).is_empty()).then_some(candidate)
}

/// Detects a punned call argument (`foo(_: name)` / label matching variable
/// name) and returns the replacement text that preserves the external selector
/// identity when renaming `old_name` -> `new_name`.
pub fn punned_label_rewrite(old_name: &str, new_name: &str, arg_text: &str) -> Option<String> {
    let trimmed = arg_text.trim();
    if let Some(rest) = trimmed.strip_prefix("_:") {
        if rest.trim() == old_name {
            return Some(format!("{old_name}: {new_name}"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::documents::Document;

    fn snapshot_of(text: &str) -> DocumentSnapshot {
        let doc = Document::new(text.to_string());
        DocumentSnapshot {
            text: doc.text,
            parse: doc.parse,
            line_index: doc.line_index,
            revision: doc.revision,
            version: doc.version,
        }
    }

    #[test]
    fn document_symbols_maintain_selection_range_within_range() {
        let doc = snapshot_of(
            "class Point {\n  x: Int = 0\n  move(_ dx: Int) -> Int = self.x + dx\n}\ndata Pair(a: Int, b: Int)\ntrait Named { name -> String }\nlet answer = 42\n",
        );
        let symbols = document_symbols(&doc);
        assert!(symbols.len() >= 4, "expected class, data, trait, let; got {}", symbols.len());
        fn check_tree(symbols: &[DocumentSymbol]) {
            for sym in symbols {
                assert!(
                    (sym.selection_range.start.line, sym.selection_range.start.character) >= (sym.range.start.line, sym.range.start.character),
                    "selection start before range start for {}",
                    sym.name
                );
                assert!(
                    (sym.selection_range.end.line, sym.selection_range.end.character) <= (sym.range.end.line, sym.range.end.character),
                    "selection end after range end for {}",
                    sym.name
                );
                if let Some(children) = &sym.children {
                    check_tree(children);
                }
            }
        }
        check_tree(&symbols);
    }

    #[test]
    fn folding_ranges_cover_imports_and_comment_blocks() {
        let doc = snapshot_of("import a\nimport b\nimport c\n/// doc line 1\n/// doc line 2\n/*\nblock\n*/\nlet x = 1\n");
        let folds = folding_ranges(&doc);
        assert!(
            folds
                .iter()
                .any(|f| f.kind == Some(FoldingRangeKind::Imports) && f.start_line == 0 && f.end_line == 2)
        );
        assert!(
            folds
                .iter()
                .any(|f| f.kind == Some(FoldingRangeKind::Comment) && f.start_line == 3 && f.end_line == 4)
        );
        assert!(
            folds
                .iter()
                .any(|f| f.kind == Some(FoldingRangeKind::Comment) && f.start_line == 5 && f.end_line == 7)
        );
    }

    #[test]
    fn selection_ranges_nest_from_inner_to_outer() {
        let doc = snapshot_of("class Box {\n  value() -> Int {\n    return 1 + 2\n  }\n}\n");
        let chains = selection_ranges(&doc, vec![Position { line: 2, character: 11 }]);
        assert_eq!(chains.len(), 1);
        let mut depth = 0usize;
        let mut cur = Some(&chains[0]);
        while let Some(node) = cur {
            depth += 1;
            cur = node.parent.as_deref();
        }
        assert!(depth >= 3, "expected nested selection chain, got depth {depth}");
    }

    #[test]
    fn punned_label_rewrite_preserves_external_selector() {
        assert_eq!(punned_label_rewrite("count", "total", "_: count"), Some("count: total".to_string()));
        assert_eq!(punned_label_rewrite("count", "total", "_: other"), None);
        assert_eq!(punned_label_rewrite("count", "total", "label: count"), None);
    }
}
