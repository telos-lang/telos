//! Projection and materialization of completed Universe module authority.
//! No source provider, interface builder, or linker is used by import.
use crate::authority::{ModuleAuthorityBuildError, ModuleAuthorityMap, ModuleAuthoritySet};
use crate::canonical_products::CanonicalExternalModuleWorld;
use crate::external_authority::ExternalModuleAuthority;
use crate::graph::*;
use crate::interface::*;
use crate::linker::*;
use crate::metadata::*;
use crate::{ModuleComponent, ModuleId, ModuleKind, ModulePath, ModuleTopology, ProjectUniverse, ResolverGeneration, TopologyNode};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_ast::ast::{
    ExactSelectorSyntax, ExportAlias, ExportItem, ImportAlias, ImportItem, ImportPath, ImportRoot, MetadataLiteral, ModuleImportDecl, PathSegment,
    ReExportDecl, SelectiveImportDecl, SelectorPatternSyntax, SelectorSlotSyntax, SelectorSpecSyntax,
};
use telos_common::identity::BUILTIN_UNIVERSE;
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorSlot};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::identity::TeloscPackageIdentity;
use telos_compiler_artifact::module_world::*;
use telos_compiler_artifact::module_world_v5::ModuleWorldV5;
use telos_compiler_artifact::module_world_v6::ModuleWorldV6;
use telos_compiler_artifact::module_world_v7::{BindingAccessV1, ModuleRouteV1, ModuleWorldV7, RoutePatternV1, RouteTargetV1};
use telos_compiler_artifact::module_world_v8::{
    ImportSelectorItemV1, LinkedModuleRouteV1, LinkedRouteOriginV1, LinkedRouteTargetV1, ModuleWorldV8, SelectorBaseV1, SelectorKindV1, SelectorPatternKindV1,
    SelectorSlotV1, SelectorSpecV1,
};
use telos_compiler_artifact::{ArtifactError, ValidationError, ValidationLimits};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use telos_type_meta::identity::{StableModuleRef, StableProjectRef};

/// Builds a private project-catalog candidate for importing an artifact.
///
/// Every package reference in the module world must be backed by a receipt from
/// the caller's trusted resolver and an existing persistent project. The package
/// identified by the artifact header is additionally bound to the digest of the
/// validated artifact bytes. The input graph is never mutated.
pub fn stage_artifact_project_authorities(
    projects: &ProjectUniverse,
    module_world: &ModuleWorldV5,
    package_identity: &TeloscPackageIdentity,
    artifact_digest: ArtifactDigest,
    resolver: &dyn crate::TrustedPackageResolver,
) -> Result<Arc<ProjectUniverse>, ArtifactError> {
    // A header cannot claim ownership solely through an external-project row:
    // the actual linked root/entry must belong to that exact package. Dependency
    // rows cannot grant publication authority to a foreign artifact.
    let entry = module_world
        .modules
        .get(module_world.entry.0 as usize)
        .ok_or_else(|| invalid("artifact entry module is absent"))?;
    if !entry.identity.path.is_empty() || !package_identity.matches_project(&entry.identity.project) {
        return Err(invalid("artifact header identity does not own its root entry module"));
    }
    // The current V4 linked targets are artifact-local ordinals. A package
    // importing another package must not embed that dependency as if it were
    // locally owned. Cross-artifact references require an explicit versioned
    // stable-reference wire format; otherwise the same native owner could be
    // published twice by independently validated artifact worlds.
    if matches!(package_identity, TeloscPackageIdentity::Package { .. })
        && module_world.modules.iter().any(|module| module.identity.project != entry.identity.project)
    {
        return Err(invalid(
            "package artifact embeds a foreign module owner; cross-artifact module references require a versioned schema",
        ));
    }

    let mut stable_projects = module_world.external_projects.iter().cloned().collect::<BTreeSet<_>>();
    stable_projects.extend(module_world.modules.iter().map(|module| module.identity.project.clone()));

    let artifact_package = match package_identity {
        TeloscPackageIdentity::Package { package, version } => {
            let mut matching = stable_projects.iter().filter(
                |project| matches!(project, StableProjectRef::Package { package: name, version: candidate, .. } if name == package && candidate == version),
            );
            let stable_project = matching
                .next()
                .cloned()
                .ok_or_else(|| invalid("package artifact header has no exact stable package owner in the module world"))?;
            if matching.next().is_some() {
                return Err(invalid("package artifact header matches multiple stable package owners"));
            }
            Some(stable_project)
        }
        TeloscPackageIdentity::Builtin { namespace, version } => {
            let exact = StableProjectRef::Builtin {
                namespace: namespace.clone(),
                version: version.clone(),
            };
            if !stable_projects.contains(&exact) {
                return Err(invalid("builtin artifact header has no exact stable builtin owner in the module world"));
            }
            None
        }
    };

    let mut staged = projects.clone();
    for stable_project in &stable_projects {
        match stable_project {
            StableProjectRef::Package { .. } => {
                let expected_digest = (artifact_package.as_ref() == Some(stable_project)).then_some(artifact_digest);
                staged
                    .register_trusted_package_authority(stable_project, expected_digest, resolver)
                    .map_err(|error| invalid(format!("package project authority rejected: {error}")))?;
            }
            StableProjectRef::Session { .. } => return Err(invalid("session project owner is forbidden")),
            StableProjectRef::Builtin { .. } | StableProjectRef::SourceArtifact { .. } => {
                if staged.resolve_stable_project(stable_project).is_none() {
                    return Err(invalid(format!("stable project has no exact persistent workspace binding: {stable_project:?}")));
                }
            }
        }
    }

    Ok(Arc::new(staged))
}

fn invalid(message: impl Into<String>) -> ArtifactError {
    ValidationError::ReferentialIntegrity(message.into()).into()
}

fn span(range: SourceRange) -> SpanV1 {
    SpanV1 {
        start: range.start as u64,
        end: range.end as u64,
    }
}
fn range(span: &SpanV1) -> Result<SourceRange, ArtifactError> {
    if span.start > span.end {
        return Err(invalid("reversed module source range"));
    }
    Ok(SourceRange {
        start: usize::try_from(span.start).map_err(|_| invalid("source start does not fit host"))?,
        end: usize::try_from(span.end).map_err(|_| invalid("source end does not fit host"))?,
    })
}
fn validate_module_id(ids: &[ModuleId], id: ArtifactModuleId) -> Result<(), ArtifactError> {
    if (id.0 as usize) < ids.len() {
        Ok(())
    } else {
        Err(invalid("out-of-range artifact module reference"))
    }
}
fn module_id(ids: &[ModuleId], id: ArtifactModuleId, allocations: &mut AllocationBudget) -> Result<ModuleId, ArtifactError> {
    let source = ids.get(id.0 as usize).ok_or_else(|| invalid("out-of-range artifact module reference"))?;
    source.clone_with_allocation_budget(allocations).map_err(allocation_error)
}
fn portable_id(ids: &BTreeMap<ModuleId, ArtifactModuleId>, id: &ModuleId) -> Result<ArtifactModuleId, ArtifactError> {
    ids.get(id)
        .copied()
        .ok_or_else(|| invalid(format!("module {id} is outside the closed artifact world")))
}
fn kind_out(kind: ModuleKind) -> ModuleKindV1 {
    match kind {
        ModuleKind::Module => ModuleKindV1::Module,
        ModuleKind::Package => ModuleKindV1::Package,
    }
}
fn kind_in(kind: &ModuleKindV1) -> ModuleKind {
    match kind {
        ModuleKindV1::Module => ModuleKind::Module,
        ModuleKindV1::Package => ModuleKind::Package,
    }
}
fn segment_out(segment: &PathSegment) -> SegmentV1 {
    SegmentV1 {
        name: segment.name.clone(),
        span: span(segment.range),
    }
}
fn segment_in(segment: &SegmentV1, allocations: &mut AllocationBudget) -> Result<PathSegment, ArtifactError> {
    ModuleComponent::validate_identifier(&segment.name).map_err(invalid)?;
    let name = allocations.string(&segment.name).map_err(allocation_error)?;
    Ok(PathSegment {
        name,
        range: range(&segment.span)?,
    })
}
fn path_out(path: &ImportPath) -> ImportPathV1 {
    ImportPathV1 {
        root: match &path.root {
            ImportRoot::Absolute(segment) => ImportRootV1::Absolute { segment: segment_out(segment) },
            ImportRoot::Relative { dots, range } => ImportRootV1::Relative {
                dots: *dots,
                span: span(*range),
            },
        },
        segments: path.segments.iter().map(segment_out).collect(),
        span: span(path.range),
    }
}
fn path_in(path: &ImportPathV1, allocations: &mut AllocationBudget) -> Result<ImportPath, ArtifactError> {
    let root = match &path.root {
        ImportRootV1::Absolute { segment } => ImportRoot::Absolute(segment_in(segment, allocations)?),
        ImportRootV1::Relative { dots, span } => {
            if *dots == 0 {
                return Err(invalid("relative import requires at least one dot"));
            }
            ImportRoot::Relative {
                dots: *dots,
                range: range(span)?,
            }
        }
    };
    let mut segments = allocations.vector::<PathSegment>(path.segments.len()).map_err(allocation_error)?;
    for s in &path.segments {
        segments.push(segment_in(s, allocations)?);
    }
    Ok(ImportPath {
        root,
        segments,
        range: range(&path.span)?,
    })
}
fn parse_import_path(raw: &str, range: SourceRange) -> Result<ImportPath, ArtifactError> {
    if raw.is_empty() {
        return Err(invalid("empty import path"));
    }
    let dots = raw.chars().take_while(|c| *c == '.').count();
    if dots > 0 {
        let rest = &raw[dots..];
        let segments = if rest.is_empty() {
            Vec::new()
        } else {
            let rest = rest.strip_prefix('/').unwrap_or(rest);
            rest.split(['.', '/'])
                .filter(|s| !s.is_empty())
                .map(|name| PathSegment { name: name.to_string(), range })
                .collect()
        };
        Ok(ImportPath {
            root: ImportRoot::Relative {
                dots: u16::try_from(dots).map_err(|_| invalid("too many leading dots in import path"))?,
                range,
            },
            segments,
            range,
        })
    } else {
        let mut parts = raw.split(['.', '/']).filter(|s| !s.is_empty());
        let first = parts.next().ok_or_else(|| invalid("empty absolute import path"))?;
        let root = ImportRoot::Absolute(PathSegment {
            name: first.to_string(),
            range,
        });
        let segments = parts.map(|name| PathSegment { name: name.to_string(), range }).collect();
        Ok(ImportPath { root, segments, range })
    }
}
fn alias_out(alias: &ImportAlias) -> AliasV1 {
    AliasV1 {
        name: alias.name.clone(),
        span: span(alias.range),
    }
}
fn alias_in(alias: &AliasV1, allocations: &mut AllocationBudget) -> Result<ImportAlias, ArtifactError> {
    if alias.name.is_empty() {
        return Err(invalid("empty import alias"));
    }
    let name = allocations.string(&alias.name).map_err(allocation_error)?;
    Ok(ImportAlias {
        name,
        range: range(&alias.span)?,
    })
}
fn require_legacy_name_selector(selector: &SelectorSpecSyntax, name: &str) -> Result<(), ArtifactError> {
    let expected = Selector::getter(name).map_err(|error| invalid(format!("invalid legacy Getter selector: {error}")))?;
    match selector.normalize() {
        Ok(telos_ast::ast::NormalizedSelectorSpec::Exact(actual)) if actual == expected => Ok(()),
        _ => Err(invalid(
            "selector-aware import/export requires a module-world schema that preserves selector capabilities",
        )),
    }
}

fn selector_kind_out(kind: SelectorKind) -> SelectorKindV1 {
    match kind {
        SelectorKind::Getter => SelectorKindV1::Getter,
        SelectorKind::Setter => SelectorKindV1::Setter,
        SelectorKind::Method => SelectorKindV1::Method,
        SelectorKind::SubscriptGet => SelectorKindV1::SubscriptGet,
        SelectorKind::SubscriptSet => SelectorKindV1::SubscriptSet,
    }
}

fn selector_pattern_kind_out(kind: &SelectorKindPattern) -> SelectorPatternKindV1 {
    match kind {
        SelectorKindPattern::AnyNamed => SelectorPatternKindV1::AnyNamed,
        SelectorKindPattern::NamedAccessors => SelectorPatternKindV1::NamedAccessors,
        SelectorKindPattern::AnySubscript => SelectorPatternKindV1::AnySubscript,
        SelectorKindPattern::Exact(kind) => SelectorPatternKindV1::Exact {
            kind: selector_kind_out(*kind),
        },
        SelectorKindPattern::Any => SelectorPatternKindV1::AnyNamed,
    }
}

fn selector_slot_out(slot: &SelectorSlotSyntax) -> SelectorSlotV1 {
    match &slot.slot {
        SelectorSlot::Positional => SelectorSlotV1::Positional { span: span(slot.range) },
        SelectorSlot::Label(name) => SelectorSlotV1::Label {
            name: name.clone(),
            span: span(slot.range),
        },
    }
}

fn selector_spec_out(selector: &SelectorSpecSyntax) -> SelectorSpecV1 {
    match selector {
        SelectorSpecSyntax::Exact(selector) => SelectorSpecV1::Exact {
            base: if selector.is_subscript {
                SelectorBaseV1::Subscript
            } else {
                SelectorBaseV1::Named { name: selector.base.clone() }
            },
            kind: selector_kind_out(selector.kind),
            slots: selector.slots.iter().map(selector_slot_out).collect(),
            base_span: span(selector.base_range),
            span: span(selector.range),
        },
        SelectorSpecSyntax::Pattern(selector) => SelectorSpecV1::Pattern {
            base: match &selector.base {
                telos_ast::ast::SelectorPatternBaseSyntax::Subscript => SelectorBaseV1::Subscript,
                telos_ast::ast::SelectorPatternBaseSyntax::Named(name) => SelectorBaseV1::Named { name: name.clone() },
                telos_ast::ast::SelectorPatternBaseSyntax::Wildcard => SelectorBaseV1::Named { name: "_".to_string() },
            },
            kind: selector_pattern_kind_out(&selector.kind),
            prefix: selector.prefix.iter().map(selector_slot_out).collect(),
            suffix: selector.suffix.iter().map(selector_slot_out).collect(),
            base_span: span(selector.base_range),
            gap_span: span(selector.gap_range.unwrap_or(selector.base_range)),
            span: span(selector.range),
        },
    }
}

fn legacy_name_selector(base: String, base_range: SourceRange, range: SourceRange) -> SelectorSpecSyntax {
    SelectorSpecSyntax::Exact(ExactSelectorSyntax {
        base,
        kind: SelectorKind::Getter,
        slots: Vec::new(),
        is_subscript: false,
        base_range,
        range,
    })
}

fn import_out(import: &ImportSurface) -> Result<ImportV1, ArtifactError> {
    match import {
        ImportSurface::Selective(value) => {
            for item in &value.items {
                require_legacy_name_selector(&item.selector, &item.name)?;
            }
        }
        ImportSurface::ReExport(value) => {
            for item in &value.items {
                require_legacy_name_selector(&item.selector, &item.local_or_remote_name)?;
            }
        }
        ImportSurface::Module(_) => {}
    }
    import_out_common(import)
}

fn import_out_common(import: &ImportSurface) -> Result<ImportV1, ArtifactError> {
    Ok(match import {
        ImportSurface::Module(value) => ImportV1::Module {
            path: path_out(&value.path),
            alias: value.alias.as_ref().map(alias_out),
            span: span(value.range),
        },
        ImportSurface::Selective(value) => ImportV1::Selective {
            path: path_out(&value.path),
            items: value
                .items
                .iter()
                .map(|item| {
                    Ok(ImportItemV1 {
                        name: item.name.clone(),
                        name_span: span(item.name_range),
                        alias: item.alias.as_ref().map(alias_out),
                        span: span(item.range),
                    })
                })
                .collect::<Result<_, ArtifactError>>()?,
            span: span(value.range),
        },
        ImportSurface::ReExport(value) => ImportV1::ReExport {
            path: path_out(&value.path),
            items: value
                .items
                .iter()
                .map(|item| {
                    Ok(ImportItemV1 {
                        name: item.local_or_remote_name.clone(),
                        name_span: span(item.name_range),
                        alias: item.alias.as_ref().map(|alias| AliasV1 {
                            name: alias.name.clone(),
                            span: span(alias.range),
                        }),
                        span: span(item.range),
                    })
                })
                .collect::<Result<_, ArtifactError>>()?,
            span: span(value.range),
        },
    })
}

fn import_out_v8(import: &ImportSurface, module: ArtifactModuleId, import_index: usize) -> Result<(ImportV1, Vec<ImportSelectorItemV1>), ArtifactError> {
    let common = import_out_common(import)?;
    let import_index = u32::try_from(import_index).map_err(|_| invalid("import index exceeds u32"))?;
    let mut selectors = Vec::new();
    let items = match import {
        ImportSurface::Selective(value) => value.items.iter().map(|item| &item.selector).collect::<Vec<_>>(),
        ImportSurface::ReExport(value) => value.items.iter().map(|item| &item.selector).collect::<Vec<_>>(),
        ImportSurface::Module(_) => Vec::new(),
    };
    selectors.reserve(items.len());
    for (item_index, selector) in items.into_iter().enumerate() {
        selectors.push(ImportSelectorItemV1 {
            module,
            import_index,
            item_index: u32::try_from(item_index).map_err(|_| invalid("import item index exceeds u32"))?,
            selector: selector_spec_out(selector),
        });
    }
    Ok((common, selectors))
}
fn selector_kind_in(kind: &SelectorKindV1) -> SelectorKind {
    match kind {
        SelectorKindV1::Getter => SelectorKind::Getter,
        SelectorKindV1::Setter => SelectorKind::Setter,
        SelectorKindV1::Method => SelectorKind::Method,
        SelectorKindV1::SubscriptGet => SelectorKind::SubscriptGet,
        SelectorKindV1::SubscriptSet => SelectorKind::SubscriptSet,
    }
}

fn selector_pattern_kind_in(kind: &SelectorPatternKindV1) -> SelectorKindPattern {
    match kind {
        SelectorPatternKindV1::AnyNamed => SelectorKindPattern::AnyNamed,
        SelectorPatternKindV1::NamedAccessors => SelectorKindPattern::NamedAccessors,
        SelectorPatternKindV1::AnySubscript => SelectorKindPattern::AnySubscript,
        SelectorPatternKindV1::Exact { kind } => SelectorKindPattern::Exact(selector_kind_in(kind)),
    }
}

fn selector_base_in(base: &SelectorBaseV1, allocations: &mut AllocationBudget) -> Result<(String, bool), ArtifactError> {
    match base {
        SelectorBaseV1::Named { name } => Ok((allocations.string(name).map_err(allocation_error)?, false)),
        SelectorBaseV1::Subscript => Ok((String::new(), true)),
    }
}

fn selector_slot_in(slot: &SelectorSlotV1, allocations: &mut AllocationBudget) -> Result<SelectorSlotSyntax, ArtifactError> {
    let (value, source_span) = match slot {
        SelectorSlotV1::Positional { span } => (SelectorSlot::Positional, span),
        SelectorSlotV1::Label { name, span } => (SelectorSlot::Label(allocations.string(name).map_err(allocation_error)?), span),
    };
    Ok(SelectorSlotSyntax {
        slot: value,
        range: range(source_span)?,
    })
}

fn selector_spec_in(selector: &SelectorSpecV1, allocations: &mut AllocationBudget) -> Result<SelectorSpecSyntax, ArtifactError> {
    Ok(match selector {
        SelectorSpecV1::Exact {
            base,
            kind,
            slots,
            base_span,
            span: selector_span,
        } => {
            let (base, is_subscript) = selector_base_in(base, allocations)?;
            let mut syntax_slots = allocations.vector::<SelectorSlotSyntax>(slots.len()).map_err(allocation_error)?;
            for slot in slots {
                syntax_slots.push(selector_slot_in(slot, allocations)?);
            }
            SelectorSpecSyntax::Exact(ExactSelectorSyntax {
                base,
                kind: selector_kind_in(kind),
                slots: syntax_slots,
                is_subscript,
                base_range: range(base_span)?,
                range: range(selector_span)?,
            })
        }
        SelectorSpecV1::Pattern {
            base,
            kind,
            prefix,
            suffix,
            base_span,
            gap_span,
            span: selector_span,
        } => {
            let (base, is_subscript) = selector_base_in(base, allocations)?;
            let mut syntax_prefix = allocations.vector::<SelectorSlotSyntax>(prefix.len()).map_err(allocation_error)?;
            for slot in prefix {
                syntax_prefix.push(selector_slot_in(slot, allocations)?);
            }
            let mut syntax_suffix = allocations.vector::<SelectorSlotSyntax>(suffix.len()).map_err(allocation_error)?;
            for slot in suffix {
                syntax_suffix.push(selector_slot_in(slot, allocations)?);
            }
            SelectorSpecSyntax::Pattern(SelectorPatternSyntax {
                base: if is_subscript {
                    telos_ast::ast::SelectorPatternBaseSyntax::Subscript
                } else {
                    telos_ast::ast::SelectorPatternBaseSyntax::Named(base)
                },
                kind: selector_pattern_kind_in(kind),
                prefix: syntax_prefix,
                suffix: syntax_suffix,
                gap_range: Some(range(gap_span)?),
                base_range: range(base_span)?,
                range: range(selector_span)?,
            })
        }
    })
}

fn import_item_selector_in(
    item: &ImportItemV1,
    item_index: usize,
    selector_context: Option<(u32, u32, &[ImportSelectorItemV1])>,
    allocations: &mut AllocationBudget,
) -> Result<SelectorSpecSyntax, ArtifactError> {
    if let Some((module, import_index, selector_rows)) = selector_context {
        let item_index = u32::try_from(item_index).map_err(|_| invalid("import item index exceeds u32"))?;
        let key = (module, import_index, item_index);
        let selector = selector_rows
            .binary_search_by_key(&key, |row| (row.module.0, row.import_index, row.item_index))
            .ok()
            .and_then(|index| selector_rows.get(index))
            .ok_or_else(|| invalid("schema-8 selector import authority is missing an item row"))?;
        selector_spec_in(&selector.selector, allocations)
    } else {
        let selector_base = allocations.string(&item.name).map_err(allocation_error)?;
        let name_range = range(&item.name_span)?;
        let item_range = range(&item.span)?;
        Ok(legacy_name_selector(selector_base, name_range, item_range))
    }
}

fn import_in(import: &ImportV1, allocations: &mut AllocationBudget) -> Result<ImportSurface, ArtifactError> {
    import_in_with_selector_context(import, None, allocations)
}

fn import_in_with_selector_context(
    import: &ImportV1,
    selector_context: Option<(u32, u32, &[ImportSelectorItemV1])>,
    allocations: &mut AllocationBudget,
) -> Result<ImportSurface, ArtifactError> {
    Ok(match import {
        ImportV1::Module { path, alias, span } => ImportSurface::Module(ModuleImportDecl {
            path: path_in(path, allocations)?,
            alias: alias.as_ref().map(|a| alias_in(a, allocations)).transpose()?,
            range: range(span)?,
        }),
        ImportV1::Selective { path, items, span } => {
            let mut item_vec = allocations.vector::<ImportItem>(items.len()).map_err(allocation_error)?;
            for (item_index, item) in items.iter().enumerate() {
                let name = allocations.string(&item.name).map_err(allocation_error)?;
                let name_range = range(&item.name_span)?;
                let item_range = range(&item.span)?;
                let alias = item.alias.as_ref().map(|a| alias_in(a, allocations)).transpose()?;
                item_vec.push(ImportItem {
                    name,
                    name_range,
                    selector: import_item_selector_in(item, item_index, selector_context, allocations)?,
                    alias,
                    range: item_range,
                });
            }
            ImportSurface::Selective(SelectiveImportDecl {
                path: path_in(path, allocations)?,
                items: item_vec,
                range: range(span)?,
            })
        }
        ImportV1::ReExport { path, items, span } => {
            let mut item_vec = allocations.vector::<ExportItem>(items.len()).map_err(allocation_error)?;
            for (item_index, item) in items.iter().enumerate() {
                let local_or_remote_name = allocations.string(&item.name).map_err(allocation_error)?;
                let name_range = range(&item.name_span)?;
                let item_range = range(&item.span)?;
                let alias = item
                    .alias
                    .as_ref()
                    .map(|alias| {
                        Ok::<_, ArtifactError>(ExportAlias {
                            name: allocations.string(&alias.name).map_err(allocation_error)?,
                            range: range(&alias.span)?,
                        })
                    })
                    .transpose()?;
                item_vec.push(ExportItem {
                    local_or_remote_name,
                    name_range,
                    selector: import_item_selector_in(item, item_index, selector_context, allocations)?,
                    alias,
                    range: item_range,
                });
            }
            ImportSurface::ReExport(ReExportDecl {
                path: path_in(path, allocations)?,
                items: item_vec,
                range: range(span)?,
            })
        }
    })
}
fn literal_out(value: &MetadataLiteral, depth: usize, limits: &ValidationLimits) -> Result<LiteralV1, ArtifactError> {
    if depth >= limits.max_recursion_depth {
        return Err(invalid("metadata nesting exceeds limit"));
    }
    Ok(match value {
        MetadataLiteral::Unit => LiteralV1::Unit,
        MetadataLiteral::Bool(value) => LiteralV1::Bool { value: *value },
        MetadataLiteral::Int(value) => LiteralV1::Int { value: value.clone() },
        MetadataLiteral::Float(value) => LiteralV1::Float { bits: value.to_bits() },
        MetadataLiteral::String(value) => LiteralV1::String { value: value.clone() },
        MetadataLiteral::Symbol(value) => LiteralV1::Symbol { value: value.clone() },
        MetadataLiteral::Tuple(values) => LiteralV1::Tuple {
            values: values.iter().map(|value| literal_out(value, depth + 1, limits)).collect::<Result<_, _>>()?,
        },
        MetadataLiteral::Record(fields) => LiteralV1::Record {
            fields: fields
                .iter()
                .map(|(name, value)| {
                    Ok(LiteralFieldV1 {
                        name: name.clone(),
                        value: literal_out(value, depth + 1, limits)?,
                    })
                })
                .collect::<Result<_, ArtifactError>>()?,
        },
    })
}
fn literal_in(value: &LiteralV1, depth: usize, limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<MetadataLiteral, ArtifactError> {
    if depth >= limits.max_recursion_depth {
        return Err(invalid("metadata nesting exceeds limit"));
    }
    Ok(match value {
        LiteralV1::Unit => MetadataLiteral::Unit,
        LiteralV1::Bool { value } => MetadataLiteral::Bool(*value),
        LiteralV1::Int { value } => MetadataLiteral::Int(allocations.string(value).map_err(allocation_error)?),
        LiteralV1::Float { bits } => MetadataLiteral::Float(f64::from_bits(*bits)),
        LiteralV1::String { value } => MetadataLiteral::String(allocations.string(value).map_err(allocation_error)?),
        LiteralV1::Symbol { value } => MetadataLiteral::Symbol(allocations.string(value).map_err(allocation_error)?),
        LiteralV1::Tuple { values } => {
            let mut tuple_vals = allocations.vector::<MetadataLiteral>(values.len()).map_err(allocation_error)?;
            for val in values {
                tuple_vals.push(literal_in(val, depth + 1, limits, allocations)?);
            }
            MetadataLiteral::Tuple(tuple_vals)
        }
        LiteralV1::Record { fields } => {
            let mut rec_fields = allocations.vector::<(String, MetadataLiteral)>(fields.len()).map_err(allocation_error)?;
            for field in fields {
                let name = allocations.string(&field.name).map_err(allocation_error)?;
                let lit = literal_in(&field.value, depth + 1, limits, allocations)?;
                rec_fields.push((name, lit));
            }
            MetadataLiteral::Record(rec_fields)
        }
    })
}
fn metadata_out(value: &ModuleMetadata, limits: &ValidationLimits) -> Result<Vec<MetadataV1>, ArtifactError> {
    value
        .attributes
        .iter()
        .map(|attribute| {
            Ok(MetadataV1 {
                target: match attribute.target {
                    MetadataTarget::Module => MetadataTargetV1::Module,
                    MetadataTarget::Package => MetadataTargetV1::Package,
                    MetadataTarget::Project => MetadataTargetV1::Project,
                },
                name: attribute.name.clone(),
                arguments: attribute.arguments.iter().map(|arg| literal_out(arg, 0, limits)).collect::<Result<_, _>>()?,
                span: span(attribute.range),
            })
        })
        .collect()
}
fn metadata_in(value: &[MetadataV1], limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<ModuleMetadata, ArtifactError> {
    let mut attributes = allocations.vector::<ModuleMetadataAttribute>(value.len()).map_err(allocation_error)?;
    for attribute in value {
        let name = allocations.string(&attribute.name).map_err(allocation_error)?;
        let mut arguments = allocations.vector::<MetadataLiteral>(attribute.arguments.len()).map_err(allocation_error)?;
        for arg in &attribute.arguments {
            arguments.push(literal_in(arg, 0, limits, allocations)?);
        }
        attributes.push(ModuleMetadataAttribute {
            target: match attribute.target {
                MetadataTargetV1::Module => MetadataTarget::Module,
                MetadataTargetV1::Package => MetadataTarget::Package,
                MetadataTargetV1::Project => MetadataTarget::Project,
            },
            name,
            arguments,
            range: range(&attribute.span)?,
        });
    }
    Ok(ModuleMetadata { attributes })
}
fn target_out(target: &LinkedReadSpec, ids: &BTreeMap<ModuleId, ArtifactModuleId>) -> Result<TargetV1, ArtifactError> {
    Ok(match target {
        LinkedReadSpec::Module(module) => TargetV1::Module {
            module: portable_id(ids, module)?,
        },
        LinkedReadSpec::Binding(symbol) => TargetV1::Binding {
            module: portable_id(ids, &symbol.module)?,
            name: symbol.name.to_string(),
        },
    })
}
fn node_out(node: &SemanticNodeId, ids: &BTreeMap<ModuleId, ArtifactModuleId>) -> Result<SemanticNodeV1, ArtifactError> {
    Ok(match node {
        SemanticNodeId::Module(module) => SemanticNodeV1::Module {
            module: portable_id(ids, module)?,
        },
        SemanticNodeId::Declaration { module, name } => SemanticNodeV1::Declaration {
            module: portable_id(ids, module)?,
            name: name.to_string(),
        },
    })
}
fn ordered_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<(), ArtifactError> {
    let mut previous = None;
    for name in names {
        if name.is_empty() || previous.is_some_and(|prev| prev >= name) {
            return Err(invalid("names must be nonempty, unique, and sorted"));
        }
        previous = Some(name);
    }
    Ok(())
}

/// Projects completed authority. Stable Universe paths define artifact-local indices.
pub fn project_module_world(world: &CanonicalExternalModuleWorld, limits: &ValidationLimits) -> Result<ModuleWorldV2, ArtifactError> {
    project_module_world_impl(world, limits, false)
}

/// Projects the Universe module world. `selector_aware` callers carry selector
/// syntax in a schema-8 sidecar, so selective items need not be Getter-only.
fn project_module_world_impl(world: &CanonicalExternalModuleWorld, limits: &ValidationLimits, selector_aware: bool) -> Result<ModuleWorldV2, ArtifactError> {
    let linked = world.linked();
    if !linked.universe.projects().is_empty() || linked.modules.keys().any(|id| !id.project.is_universe()) {
        return Err(invalid("v2 Universe projection cannot persist user project graph identities"));
    }
    if linked.modules.len() > limits.max_modules {
        return Err(invalid("too many canonical modules"));
    }
    let ids = linked
        .modules
        .keys()
        .enumerate()
        .map(|(index, id)| {
            Ok((
                id.clone(),
                ArtifactModuleId(u32::try_from(index).map_err(|_| invalid("module index exceeds u32"))?),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, ArtifactError>>()?;
    let modules = linked
        .modules
        .iter()
        .map(|(id, module)| {
            let interface = world.interfaces().get(id).ok_or_else(|| invalid("missing canonical interface"))?;
            if interface.metadata != module.interface.metadata {
                return Err(invalid("unlinked and linked metadata differ"));
            }
            let node = world.topology().nodes.get(id).ok_or_else(|| invalid("missing canonical topology node"))?;
            let identity = StableModuleRef {
                project: match &id.project {
                    crate::ProjectIdentity::Universe => StableProjectRef::Builtin {
                        namespace: BUILTIN_UNIVERSE.namespace.into(),
                        version: BUILTIN_UNIVERSE.version.into(),
                    },
                    crate::ProjectIdentity::Resolved(_) => {
                        return Err(invalid("v2 Universe projection cannot persist user project graph identities"));
                    }
                    crate::ProjectIdentity::Synthetic(_) => {
                        return Err(invalid("synthetic project cannot be projected into stable artifact"));
                    }
                },
                path: id
                    .path
                    .components()
                    .iter()
                    .map(|part| part.as_str().into())
                    .collect::<Vec<Box<str>>>()
                    .into_boxed_slice(),
            };
            Ok(ModuleV2 {
                identity,
                path: id.path.components().iter().map(|part| part.as_str().to_owned()).collect(),
                kind: kind_out(interface.kind),
                declarations: interface
                    .declarations
                    .iter()
                    .map(|(name, declaration)| {
                        if name != &declaration.name {
                            return Err(invalid("declaration key/name mismatch"));
                        }
                        Ok(DeclarationV1 {
                            name: name.clone(),
                            semantics: match declaration.semantics {
                                ModuleBindingSemantics::Runtime { mutable } => BindingSemanticsV1::Runtime { mutable },
                                ModuleBindingSemantics::StaticConstant => BindingSemanticsV1::StaticConstant,
                                ModuleBindingSemantics::Declaration => BindingSemanticsV1::Declaration,
                            },
                            span: span(declaration.range),
                        })
                    })
                    .collect::<Result<_, _>>()?,
                exports: interface
                    .getter_routes()
                    .map(|(name, route)| {
                        Ok(ExportV1 {
                            exported_name: name.to_string(),
                            internal_name: name.to_string(),
                            target: match &route.target {
                                UnlinkedModuleRouteTarget::LocalBinding { name, .. } => UnlinkedTargetV1::Local { name: name.to_string() },
                                UnlinkedModuleRouteTarget::ReExport { path, remote } => UnlinkedTargetV1::ReExport {
                                    path: path_out(path),
                                    remote: remote.name().map(|s| s.to_string()).unwrap_or_else(|| remote.encode()),
                                },
                                UnlinkedModuleRouteTarget::CanonicalBinding { module, name, .. } => UnlinkedTargetV1::CanonicalDeclaration {
                                    module: portable_id(&ids, module)?,
                                    name: name.to_string(),
                                },
                                UnlinkedModuleRouteTarget::LocalFunction { selector } => UnlinkedTargetV1::Local { name: selector.encode() },
                                UnlinkedModuleRouteTarget::ImportedLocal { local, .. } => UnlinkedTargetV1::Local { name: local.to_string() },
                                UnlinkedModuleRouteTarget::Module { .. } => UnlinkedTargetV1::Local { name: name.to_string() },
                            },
                            span: span(route.range),
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
                imports: interface
                    .imports
                    .iter()
                    .map(|import| if selector_aware { import_out_common(import) } else { import_out(import) })
                    .collect::<Result<_, ArtifactError>>()?,
                exposed_children: interface.exposed_children.iter().map(|part| part.as_str().to_owned()).collect(),
                metadata: metadata_out(&interface.metadata, limits)?,
                linked_exports: module
                    .interface
                    .getter_routes()
                    .map(|(name, route)| {
                        let read = match &route.target {
                            LinkedModuleRouteTarget::Binding { symbol, .. } => LinkedReadSpec::Binding(symbol.clone()),
                            LinkedModuleRouteTarget::Module(module) => LinkedReadSpec::Module(module.clone()),
                            LinkedModuleRouteTarget::Function { module, .. } => LinkedReadSpec::Module(module.clone()),
                        };
                        Ok(LinkedExportV1 {
                            name: name.to_string(),
                            target: target_out(&read, &ids)?,
                            span: span(route.range),
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
                globals: module
                    .bindings
                    .local_globals
                    .iter()
                    .map(|(name, index)| BindingV1 {
                        name: name.to_string(),
                        index: index.0,
                    })
                    .collect(),
                import_bindings: module
                    .bindings
                    .imports
                    .iter()
                    .map(|(name, index)| BindingV1 {
                        name: name.to_string(),
                        index: index.0,
                    })
                    .collect(),
                linked_reads: module.linked_reads.iter().map(|read| target_out(read, &ids)).collect::<Result<_, _>>()?,
                runtime_dependencies: module.runtime_dependencies.iter().map(|id| portable_id(&ids, id)).collect::<Result<_, _>>()?,
                references: linked
                    .graphs
                    .references
                    .edges_from(id)
                    .iter()
                    .map(|edge| {
                        if &edge.from != id {
                            return Err(invalid("reference graph source mismatch"));
                        }
                        Ok(ReferenceV1 {
                            target: portable_id(&ids, &edge.to)?,
                            kind: reference_out(edge.kind),
                            span: span(edge.range),
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
                runtime_edges: linked
                    .graphs
                    .runtime
                    .edges_from(id)
                    .iter()
                    .map(|edge| {
                        if &edge.importer != id {
                            return Err(invalid("runtime graph source mismatch"));
                        }
                        Ok(RuntimeEdgeV1 {
                            dependency: portable_id(&ids, &edge.dependency)?,
                            reason: runtime_out(edge.reason),
                            span: span(edge.range),
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
                topology_parent: node.parent.as_ref().map(|id| portable_id(&ids, id)).transpose()?,
                topology_children: world
                    .topology()
                    .children
                    .get(id)
                    .into_iter()
                    .flatten()
                    .map(|id| portable_id(&ids, id))
                    .collect::<Result<_, _>>()?,
                interface_fingerprint: interface.fingerprint().raw(),
                linked_interface_fingerprint: module.interface.fingerprint().raw(),
                dependency_fingerprint: crate::fingerprint::linked_dependency_fingerprint(module).raw(),
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let semantic_rows = linked
        .graphs
        .semantics
        .nodes()
        .iter()
        .map(|node| {
            Ok(SemanticRowV1 {
                node: node_out(node, &ids)?,
                edges: linked
                    .graphs
                    .semantics
                    .edges_from(node)
                    .iter()
                    .map(|edge| {
                        if &edge.from != node {
                            return Err(invalid("semantic graph source mismatch"));
                        }
                        Ok(SemanticEdgeV1 {
                            target: node_out(&edge.to, &ids)?,
                            kind: semantic_out(edge.kind),
                            span: span(edge.range),
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
            })
        })
        .collect::<Result<_, ArtifactError>>()?;
    let mut wire = ModuleWorldV2 {
        entry: portable_id(&ids, &linked.entry)?,
        initialization_order: linked.initialization_order.iter().map(|id| portable_id(&ids, id)).collect::<Result<_, _>>()?,
        modules,
        semantic_rows,
        external_projects: vec![],
        topology_fingerprint: 0,
    };
    wire.refresh_portable_topology_fingerprint()?;
    Ok(wire)
}

/// Projects source and semantic products together with the finalized executable runtime graph.
pub fn project_executable_module_world(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    limits: &ValidationLimits,
) -> Result<ModuleWorldV3, ArtifactError> {
    let (projected, _) = project_executable_module_world_with_ids(world, executable, limits)?;
    Ok(projected)
}

/// Projects the finalized module world plus the complete canonical execution
/// environment contract. The V4 schedule and proofs are relocated through the
/// same closed module-id map that projected V3; targets outside that closure
/// are publication errors.
pub fn project_executable_module_world_v4(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    bootstrap_order: &[ModuleId],
    availability: &AvailabilityContract,
    limits: &ValidationLimits,
) -> Result<ModuleWorldV4, ArtifactError> {
    project_executable_module_world_v4_impl(world, executable, bootstrap_order, availability, limits, false)
}

fn project_executable_module_world_v4_impl(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    bootstrap_order: &[ModuleId],
    availability: &AvailabilityContract,
    limits: &ValidationLimits,
    selector_aware: bool,
) -> Result<ModuleWorldV4, ArtifactError> {
    let (previous, ids) = project_executable_module_world_with_ids_impl(world, executable, limits, selector_aware)?;

    let bootstrap_modules = bootstrap_order
        .iter()
        .map(|module| portable_id(&ids, module))
        .collect::<Result<Vec<_>, ArtifactError>>()?;

    let mut bootstrap_availability = availability
        .proofs()
        .map(|proof| {
            Ok(AvailabilityProofV1 {
                target: availability_target_out(&proof.target, &ids)?,
                product: availability_product_out(proof.product),
                authority: availability_authority_out(proof.authority),
                available_at: availability_timing_out(proof.available_at),
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    bootstrap_availability.sort_by(AvailabilityProofV1::canonical_cmp);

    let projected = ModuleWorldV4::new(previous, bootstrap_modules, bootstrap_availability);
    projected.validate(limits)?;
    Ok(projected)
}

/// Projects the closed Universe executable module world into schema 8.
///
/// The V4 rows are lifted to V5 and extended with exact selector routes,
/// route patterns, final linked routes, and selector-import sidecar rows, so
/// selector-aware imports and exports survive publication.
pub fn project_executable_module_world_v8(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    bootstrap_order: &[ModuleId],
    availability: &AvailabilityContract,
    limits: &ValidationLimits,
) -> Result<ModuleWorldV8, ArtifactError> {
    use telos_compiler_artifact::module_world_v5::ModuleRefV1;

    let v4 = project_executable_module_world_v4_impl(world, executable, bootstrap_order, availability, limits, true)?;
    let mut base = ModuleWorldV5::from(v4);
    let local_ids = local_module_ids(world)?;
    let mut selector_imports = Vec::new();
    for ((module, _), row) in world.linked().modules.iter().zip(base.modules.iter_mut()) {
        let interface = world.interfaces().get(module).ok_or_else(|| invalid("missing canonical interface"))?;
        row.interface_fingerprint = crate::fingerprint::interface_fingerprint_v8(interface).raw();
        let module_id = *local_ids.get(module).ok_or_else(|| invalid("linked module is absent from local identities"))?;
        for (import_index, import) in interface.imports.iter().enumerate() {
            let (_, mut selectors) = import_out_v8(import, module_id, import_index)?;
            selector_imports.append(&mut selectors);
        }
    }
    let module_ref = |module: &ModuleId| {
        local_ids
            .get(module)
            .map(|id| ModuleRefV1::Local { module: *id })
            .ok_or_else(|| invalid(format!("Universe route target is outside the artifact: {module}")))
    };
    let (routes, route_patterns) = project_module_routes_with_refs(world, &module_ref)?;
    let linked_routes = project_linked_routes(world, &local_ids, &module_ref, &route_patterns)?;
    base.refresh_portable_topology_fingerprint()?;
    let projected = ModuleWorldV8 {
        module_world: ModuleWorldV7 {
            module_world: base,
            routes,
            route_patterns,
        },
        linked_routes,
        selector_imports,
    };
    projected.validate(limits)?;
    Ok(projected)
}

fn local_module_ids(world: &CanonicalExternalModuleWorld) -> Result<BTreeMap<ModuleId, ArtifactModuleId>, ArtifactError> {
    world
        .linked()
        .modules
        .keys()
        .enumerate()
        .map(|(index, module)| {
            Ok((
                module.clone(),
                ArtifactModuleId(u32::try_from(index).map_err(|_| invalid("module index exceeds u32"))?),
            ))
        })
        .collect()
}

/// Projects package-owned modules and their references to external module
/// identities into schema 5. `stable_module_ref` is supplied by the caller so
/// this crate can project wire identities without owning semantic identity
/// policy.
pub fn project_package_module_world_v5(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    external: &dyn crate::ExternalModuleAuthority,
    stable_module_ref: &dyn Fn(&ModuleId) -> StableModuleRef,
    availability: &AvailabilityContract,
    limits: &ValidationLimits,
) -> Result<ModuleWorldV5, ArtifactError> {
    project_package_module_world_base(world, executable, external, stable_module_ref, availability, limits)
}

/// Projects package module authority to schema 7, carrying canonical selector
/// routes and unexpanded route patterns.
pub fn project_package_module_world_v7(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    external: &dyn crate::ExternalModuleAuthority,
    stable_module_ref: &dyn Fn(&ModuleId) -> StableModuleRef,
    availability: &AvailabilityContract,
    limits: &ValidationLimits,
) -> Result<ModuleWorldV7, ArtifactError> {
    let mut module_world = project_package_module_world_base(world, executable, external, stable_module_ref, availability, limits)?;
    let (routes, route_patterns) = project_module_routes(world)?;
    module_world.refresh_portable_topology_fingerprint()?;
    let projected = ModuleWorldV7 {
        module_world,
        routes,
        route_patterns,
    };
    projected.validate(limits)?;
    Ok(projected)
}

/// Projects route provenance and the linker's final route targets for a package.
pub fn project_package_module_world_v8(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    external: &dyn crate::ExternalModuleAuthority,
    stable_module_ref: &dyn Fn(&ModuleId) -> StableModuleRef,
    availability: &AvailabilityContract,
    limits: &ValidationLimits,
) -> Result<ModuleWorldV8, ArtifactError> {
    use telos_compiler_artifact::module_world_v5::{ExternalModuleIndex, ModuleRefV1};

    let (mut base, selector_imports) = project_package_module_world_base_v8(world, executable, external, stable_module_ref, availability, limits)?;
    for ((module, _), row) in world.linked().modules.iter().zip(base.modules.iter_mut()) {
        let interface = world.interfaces().get(module).ok_or_else(|| invalid("missing canonical interface"))?;
        row.interface_fingerprint = crate::fingerprint::interface_fingerprint_v8(interface).raw();
    }
    let local_ids = world
        .linked()
        .modules
        .keys()
        .enumerate()
        .map(|(index, module)| {
            Ok((
                module.clone(),
                ArtifactModuleId(u32::try_from(index).map_err(|_| invalid("module index exceeds u32"))?),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, ArtifactError>>()?;
    let module_ref = |module: &ModuleId| {
        if let Some(id) = local_ids.get(module) {
            return Ok(ModuleRefV1::Local { module: *id });
        }
        let stable = stable_module_ref(module);
        let index = base
            .external_modules
            .binary_search(&stable)
            .map_err(|_| invalid(format!("external route target is absent from the artifact: {module}")))?;
        Ok(ModuleRefV1::External {
            module: ExternalModuleIndex(u32::try_from(index).map_err(|_| invalid("external module index exceeds u32"))?),
        })
    };
    let (routes, route_patterns) = project_module_routes_with_refs(world, &module_ref)?;
    let linked_routes = project_linked_routes(world, &local_ids, &module_ref, &route_patterns)?;
    base.refresh_portable_topology_fingerprint()?;
    let projected = ModuleWorldV8 {
        module_world: ModuleWorldV7 {
            module_world: base,
            routes,
            route_patterns,
        },
        linked_routes,
        selector_imports,
    };
    projected.validate(limits)?;
    Ok(projected)
}

/// Projects the linker's final route targets with their exact or pattern provenance.
fn project_linked_routes(
    world: &CanonicalExternalModuleWorld,
    local_ids: &BTreeMap<ModuleId, ArtifactModuleId>,
    module_ref: &dyn Fn(&ModuleId) -> Result<telos_compiler_artifact::module_world_v5::ModuleRefV1, ArtifactError>,
    route_patterns: &[RoutePatternV1],
) -> Result<Vec<LinkedModuleRouteV1>, ArtifactError> {
    let mut linked_routes = Vec::new();
    for (module, linked) in &world.linked().modules {
        let id = *local_ids.get(module).ok_or_else(|| invalid("linked module is absent from local identities"))?;
        for (selector, route) in &linked.interface.routes {
            let target = match &route.target {
                LinkedModuleRouteTarget::Binding { symbol, semantics, access } => LinkedRouteTargetV1::Binding {
                    module: module_ref(&symbol.module)?,
                    name: symbol.name.to_string(),
                    semantics: match semantics {
                        ModuleBindingSemantics::Runtime { mutable } => BindingSemanticsV1::Runtime { mutable: *mutable },
                        ModuleBindingSemantics::StaticConstant => BindingSemanticsV1::StaticConstant,
                        ModuleBindingSemantics::Declaration => BindingSemanticsV1::Declaration,
                    },
                    access: match access {
                        ModuleBindingAccess::Get => BindingAccessV1::Get,
                        ModuleBindingAccess::Set => BindingAccessV1::Set,
                    },
                },
                LinkedModuleRouteTarget::Function { module, selector } => LinkedRouteTargetV1::Function {
                    module: module_ref(module)?,
                    selector: selector.encode(),
                },
                LinkedModuleRouteTarget::Module(module) => LinkedRouteTargetV1::Module { module: module_ref(module)? },
            };
            let origin = if world.interfaces().get(module).is_some_and(|interface| interface.routes.contains_key(selector)) {
                LinkedRouteOriginV1::Exact
            } else {
                let mut matching_origins = route_patterns.iter().enumerate().filter_map(|(index, pattern)| {
                    if pattern.module != id || pattern.span != span(route.range) {
                        return None;
                    }
                    let remote_pattern = SelectorPattern::try_decode_pattern(&pattern.remote).ok()?;
                    let remote = Selector::new(remote_pattern.base.as_exact()?, selector.kind, selector.slots.clone()).ok()?;
                    if !remote_pattern.matches(&remote) {
                        return None;
                    }
                    let public = match &pattern.public_base {
                        Some(base) => telos_common::selector::rebase_selector(&remote, base).ok()?,
                        None => remote.clone(),
                    };
                    (public == *selector).then_some((index, remote))
                });
                let (index, remote) = matching_origins.next().ok_or_else(|| invalid("linked route has no matching source pattern"))?;
                if matching_origins.next().is_some() {
                    return Err(invalid("linked route has ambiguous source pattern provenance"));
                }
                LinkedRouteOriginV1::Pattern {
                    pattern_index: u32::try_from(index).map_err(|_| invalid("route pattern index exceeds u32"))?,
                    remote_selector: remote.encode(),
                }
            };
            linked_routes.push(LinkedModuleRouteV1 {
                module: id,
                public_selector: selector.encode(),
                target,
                origin,
                span: span(route.range),
            });
        }
    }
    linked_routes.sort_by(|a, b| {
        let a_selector = Selector::try_decode_exact(&a.public_selector).expect("selector was encoded from a canonical selector");
        let b_selector = Selector::try_decode_exact(&b.public_selector).expect("selector was encoded from a canonical selector");
        (a.module.0, a_selector).cmp(&(b.module.0, b_selector))
    });
    Ok(linked_routes)
}

fn project_module_routes(world: &CanonicalExternalModuleWorld) -> Result<(Vec<ModuleRouteV1>, Vec<RoutePatternV1>), ArtifactError> {
    project_module_routes_with_refs(world, &|target| {
        let index = world
            .linked()
            .modules
            .keys()
            .position(|module| module == target)
            .ok_or_else(|| invalid("canonical binding target module not in artifact"))?;
        Ok(telos_compiler_artifact::module_world_v5::ModuleRefV1::Local {
            module: ArtifactModuleId(u32::try_from(index).map_err(|_| invalid("module index exceeds u32"))?),
        })
    })
}

fn project_module_routes_with_refs(
    world: &CanonicalExternalModuleWorld,
    module_ref: &dyn Fn(&ModuleId) -> Result<telos_compiler_artifact::module_world_v5::ModuleRefV1, ArtifactError>,
) -> Result<(Vec<ModuleRouteV1>, Vec<RoutePatternV1>), ArtifactError> {
    let mut routes = Vec::new();
    let mut route_patterns = Vec::new();

    for (index, module) in world.linked().modules.keys().enumerate() {
        let interface = world.interfaces().get(module).ok_or_else(|| invalid("missing canonical interface"))?;
        let module_id = ArtifactModuleId(u32::try_from(index).map_err(|_| invalid("module index exceeds u32"))?);

        for (selector, route) in &interface.routes {
            let target = match &route.target {
                UnlinkedModuleRouteTarget::LocalBinding { name, semantics, access } => RouteTargetV1::LocalBinding {
                    name: name.to_string(),
                    semantics: match semantics {
                        ModuleBindingSemantics::Runtime { mutable } => BindingSemanticsV1::Runtime { mutable: *mutable },
                        ModuleBindingSemantics::StaticConstant => BindingSemanticsV1::StaticConstant,
                        ModuleBindingSemantics::Declaration => BindingSemanticsV1::Declaration,
                    },
                    access: match access {
                        ModuleBindingAccess::Get => BindingAccessV1::Get,
                        ModuleBindingAccess::Set => BindingAccessV1::Set,
                    },
                },
                UnlinkedModuleRouteTarget::LocalFunction { selector } => RouteTargetV1::LocalFunction { selector: selector.encode() },
                UnlinkedModuleRouteTarget::ImportedLocal { local, local_selector } => RouteTargetV1::ImportedLocal {
                    local: local.to_string(),
                    local_selector: local_selector.encode(),
                },
                UnlinkedModuleRouteTarget::ReExport { path, remote } => RouteTargetV1::ReExport {
                    import_path: path.to_string(),
                    remote: remote.encode(),
                },
                UnlinkedModuleRouteTarget::CanonicalBinding {
                    module: target_mod,
                    name,
                    semantics,
                    access,
                } => RouteTargetV1::CanonicalBinding {
                    module: module_ref(target_mod)?,
                    name: name.to_string(),
                    semantics: match semantics {
                        ModuleBindingSemantics::Runtime { mutable } => BindingSemanticsV1::Runtime { mutable: *mutable },
                        ModuleBindingSemantics::StaticConstant => BindingSemanticsV1::StaticConstant,
                        ModuleBindingSemantics::Declaration => BindingSemanticsV1::Declaration,
                    },
                    access: match access {
                        ModuleBindingAccess::Get => BindingAccessV1::Get,
                        ModuleBindingAccess::Set => BindingAccessV1::Set,
                    },
                },
                UnlinkedModuleRouteTarget::Module { path } => RouteTargetV1::Module { import_path: path.to_string() },
            };

            routes.push(ModuleRouteV1 {
                module: module_id,
                public_selector: selector.encode(),
                target,
                span: span(route.range),
            });
        }

        for pattern in &interface.route_patterns {
            route_patterns.push(RoutePatternV1 {
                module: module_id,
                import_path: pattern.path.to_string(),
                remote: pattern.remote.encode(),
                public_base: pattern.public_base.as_ref().map(|b| b.to_string()),
                span: span(pattern.range),
            });
        }
    }

    routes.sort_by(|a, b| {
        let sel_a = Selector::try_decode_exact(&a.public_selector).unwrap();
        let sel_b = Selector::try_decode_exact(&b.public_selector).unwrap();
        (a.module.0, sel_a).cmp(&(b.module.0, sel_b))
    });

    Ok((routes, route_patterns))
}

fn project_package_module_world_base(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    external: &dyn crate::ExternalModuleAuthority,
    stable_module_ref: &dyn Fn(&ModuleId) -> StableModuleRef,
    availability: &AvailabilityContract,
    limits: &ValidationLimits,
) -> Result<ModuleWorldV5, ArtifactError> {
    project_package_module_world_base_impl(world, executable, external, stable_module_ref, availability, limits, false).map(|(world, _)| world)
}

fn project_package_module_world_base_v8(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    external: &dyn crate::ExternalModuleAuthority,
    stable_module_ref: &dyn Fn(&ModuleId) -> StableModuleRef,
    availability: &AvailabilityContract,
    limits: &ValidationLimits,
) -> Result<(ModuleWorldV5, Vec<ImportSelectorItemV1>), ArtifactError> {
    project_package_module_world_base_impl(world, executable, external, stable_module_ref, availability, limits, true)
}

fn project_package_module_world_base_impl(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    external: &dyn crate::ExternalModuleAuthority,
    stable_module_ref: &dyn Fn(&ModuleId) -> StableModuleRef,
    availability: &AvailabilityContract,
    limits: &ValidationLimits,
    include_selector_imports: bool,
) -> Result<(ModuleWorldV5, Vec<ImportSelectorItemV1>), ArtifactError> {
    use telos_compiler_artifact::module_world_v5 as v5;

    let linked = world.linked();
    if linked.modules.len() != executable.modules.len()
        || linked.modules.keys().any(|module| !executable.modules.contains_key(module))
        || executable.modules.keys().any(|module| !linked.modules.contains_key(module))
    {
        return Err(invalid("formal and finalized executable module closures differ"));
    }
    if linked.entry != executable.entry {
        return Err(invalid("formal and finalized executable entry modules differ"));
    }
    if linked.modules.len() > limits.max_modules {
        return Err(invalid("too many canonical modules"));
    }

    let local_ids = linked
        .modules
        .keys()
        .enumerate()
        .map(|(index, module)| {
            Ok((
                module.clone(),
                ArtifactModuleId(u32::try_from(index).map_err(|_| invalid("module index exceeds u32"))?),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, ArtifactError>>()?;
    let package_owner = linked.entry.project;
    if !matches!(package_owner, crate::ProjectIdentity::Resolved(_)) {
        return Err(invalid("package entry module must belong to a resolved package project"));
    }
    if local_ids.keys().any(|module| module.project != package_owner) {
        return Err(invalid("package module world contains a foreign local module owner"));
    }

    // Inventory only references that have a wire position capable of naming
    // an external module. Entry, schedule, topology, and semantic row owners
    // are checked as local-only during projection.
    let mut referenced = linked.modules.keys().cloned().collect::<BTreeSet<_>>();
    for (id, module) in &linked.modules {
        let interface = world.interfaces().get(id).ok_or_else(|| invalid("missing canonical interface"))?;
        for route in interface.routes.values() {
            if let UnlinkedModuleRouteTarget::CanonicalBinding { module, .. } = &route.target {
                referenced.insert(module.clone());
            }
        }
        for route in module.interface.routes.values() {
            match &route.target {
                LinkedModuleRouteTarget::Binding { symbol, .. } => {
                    referenced.insert(symbol.module.clone());
                }
                LinkedModuleRouteTarget::Module(module) => {
                    referenced.insert(module.clone());
                }
                LinkedModuleRouteTarget::Function { module, .. } => {
                    referenced.insert(module.clone());
                }
            }
        }
        let finalized = executable.modules.get(id).ok_or_else(|| invalid("finalized executable module is missing"))?;
        for read in &finalized.linked_reads {
            collect_linked_read_modules(read, &mut referenced);
        }
        referenced.extend(finalized.runtime_dependencies.iter().cloned());
        for edge in linked.graphs.references.edges_from(id) {
            referenced.insert(edge.to.clone());
        }
        for edge in linked.graphs.runtime.edges_from(id) {
            referenced.insert(edge.dependency.clone());
        }
    }
    for node in linked.graphs.semantics.nodes() {
        for edge in linked.graphs.semantics.edges_from(&node) {
            collect_semantic_node_modules(&edge.to, &mut referenced);
        }
    }
    for witness in executable.runtime_availability_witnesses() {
        if let Some(target) = &witness.requirement.read_target {
            collect_linked_read_modules(target, &mut referenced);
        }
        referenced.insert(witness.requirement.dependency.clone());
        referenced.insert(witness.proof.target.module().clone());
    }

    let mut stable_by_module = BTreeMap::new();
    for module in &referenced {
        if !local_ids.contains_key(module) && !external.contains(module) {
            return Err(invalid(format!("module {module} is neither owned nor provided by the dependency base")));
        }
        let stable = stable_module_ref(module);
        if stable.path.len() != module.path.components().len()
            || !stable
                .path
                .iter()
                .zip(module.path.components())
                .all(|(stable, local)| stable.as_ref() == local.as_str())
        {
            return Err(invalid(format!("stable module conversion changed the path for {module}")));
        }
        stable_by_module.insert(module.clone(), stable);
    }

    let mut owned_project = None;
    let mut owned_identities = BTreeSet::new();
    for module in local_ids.keys() {
        let stable = stable_by_module
            .get(module)
            .ok_or_else(|| invalid("owned module is absent from the stable identity map"))?;
        if owned_project.as_ref().is_some_and(|project| project != &stable.project) {
            return Err(invalid("package modules map to multiple publishing projects"));
        }
        if !matches!(&stable.project, StableProjectRef::Package { .. }) {
            return Err(invalid("package-owned modules must use a persistent package identity"));
        }
        owned_project = Some(stable.project.clone());
        if !owned_identities.insert(stable.clone()) {
            return Err(invalid("multiple owned modules map to the same stable module identity"));
        }
    }

    // External ordinals are independent of traversal and source registration
    // order. The set is minimal because it contains only wire-capable refs.
    let external_modules = stable_by_module
        .iter()
        .filter(|(module, _)| !local_ids.contains_key(*module))
        .map(|(_, stable)| stable.clone())
        .collect::<BTreeSet<_>>();
    let external_ids = external_modules
        .iter()
        .enumerate()
        .map(|(index, module)| {
            Ok((
                module.clone(),
                v5::ExternalModuleIndex(u32::try_from(index).map_err(|_| invalid("external module index exceeds u32"))?),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, ArtifactError>>()?;
    let mut external_project_set = external_modules.iter().map(|module| module.project.clone()).collect::<BTreeSet<_>>();
    if let Some(owned_project) = owned_project.as_ref() {
        if external_project_set.contains(owned_project) {
            return Err(invalid("package-owned and external modules have the same stable project identity"));
        }
    }

    let mut selector_imports = Vec::new();
    let modules = linked
        .modules
        .iter()
        .enumerate()
        .map(|(module_index, (id, module))| {
            let finalized = executable.modules.get(id).ok_or_else(|| invalid("finalized executable module is missing"))?;
            let interface = world.interfaces().get(id).ok_or_else(|| invalid("missing canonical interface"))?;
            if interface.metadata != module.interface.metadata {
                return Err(invalid("unlinked and linked metadata differ"));
            }
            let node = world.topology().nodes.get(id).ok_or_else(|| invalid("missing canonical topology node"))?;
            let identity = stable_by_module.get(id).ok_or_else(|| invalid("owned module identity is absent"))?.clone();
            let imports = if include_selector_imports {
                let module_id = ArtifactModuleId(u32::try_from(module_index).map_err(|_| invalid("module index exceeds u32"))?);
                let mut rows = Vec::with_capacity(interface.imports.len());
                for (import_index, import) in interface.imports.iter().enumerate() {
                    let (projected, mut selectors) = import_out_v8(import, module_id, import_index)?;
                    rows.push(projected);
                    selector_imports.append(&mut selectors);
                }
                rows
            } else {
                interface.imports.iter().map(import_out).collect::<Result<_, _>>()?
            };
            let exports = interface
                .getter_routes()
                .map(|(name, route)| {
                    let target = match &route.target {
                        UnlinkedModuleRouteTarget::LocalBinding { name: local_name, .. } => v5::UnlinkedTargetV2::Local { name: local_name.to_string() },
                        UnlinkedModuleRouteTarget::ReExport { path, remote } => v5::UnlinkedTargetV2::ReExport {
                            path: path_out(path),
                            remote: remote.name().unwrap_or("").to_string(),
                        },
                        UnlinkedModuleRouteTarget::CanonicalBinding { module, name: target_name, .. } => v5::UnlinkedTargetV2::CanonicalDeclaration {
                            module: package_module_ref(module, &local_ids, &stable_by_module, &external_ids)?,
                            name: target_name.to_string(),
                        },
                        UnlinkedModuleRouteTarget::Module { path } => v5::UnlinkedTargetV2::ReExport {
                            path: path_out(path),
                            remote: name.to_string(),
                        },
                        UnlinkedModuleRouteTarget::LocalFunction { .. } | UnlinkedModuleRouteTarget::ImportedLocal { .. } => {
                            v5::UnlinkedTargetV2::Local { name: name.to_string() }
                        }
                    };
                    Ok(v5::ExportV2 {
                        exported_name: name.to_string(),
                        internal_name: match &route.target {
                            UnlinkedModuleRouteTarget::LocalBinding { name: local_name, .. } => local_name.to_string(),
                            UnlinkedModuleRouteTarget::CanonicalBinding { name: target_name, .. } => target_name.to_string(),
                            UnlinkedModuleRouteTarget::ReExport { remote, .. } => remote.name().unwrap_or("").to_string(),
                            UnlinkedModuleRouteTarget::Module { .. } => name.to_string(),
                            UnlinkedModuleRouteTarget::LocalFunction { selector } => selector.name().unwrap_or("").to_string(),
                            UnlinkedModuleRouteTarget::ImportedLocal { local, .. } => local.to_string(),
                        },
                        target,
                        span: span(route.range),
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?;
            let linked_exports = module
                .interface
                .getter_routes()
                .map(|(name, route)| {
                    let read = match &route.target {
                        LinkedModuleRouteTarget::Binding { symbol, .. } => LinkedReadSpec::Binding(symbol.clone()),
                        LinkedModuleRouteTarget::Module(module) => LinkedReadSpec::Module(module.clone()),
                        LinkedModuleRouteTarget::Function { module, .. } => LinkedReadSpec::Module(module.clone()),
                    };
                    Ok(v5::LinkedExportV2 {
                        name: name.to_string(),
                        target: package_target(&read, &local_ids, &stable_by_module, &external_ids)?,
                        span: span(route.range),
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?;
            let references = linked
                .graphs
                .references
                .edges_from(id)
                .iter()
                .map(|edge| {
                    if &edge.from != id {
                        return Err(invalid("reference graph source mismatch"));
                    }
                    Ok(v5::ReferenceV2 {
                        target: package_module_ref(&edge.to, &local_ids, &stable_by_module, &external_ids)?,
                        kind: reference_out(edge.kind),
                        span: span(edge.range),
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?;
            let runtime_edges = executable
                .graphs
                .runtime
                .edges_from(id)
                .iter()
                .map(|edge| {
                    if &edge.importer != id {
                        return Err(invalid("finalized runtime graph source mismatch"));
                    }
                    Ok(v5::RuntimeEdgeV2 {
                        dependency: package_module_ref(&edge.dependency, &local_ids, &stable_by_module, &external_ids)?,
                        reason: runtime_out(edge.reason),
                        span: span(edge.range),
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?;
            Ok(v5::ModuleV3 {
                identity,
                path: id.path.components().iter().map(|part| part.as_str().to_owned()).collect(),
                kind: kind_out(interface.kind),
                declarations: interface
                    .declarations
                    .iter()
                    .map(|(name, declaration)| {
                        if name != &declaration.name {
                            return Err(invalid("declaration key/name mismatch"));
                        }
                        Ok(DeclarationV1 {
                            name: name.clone(),
                            semantics: match declaration.semantics {
                                ModuleBindingSemantics::Runtime { mutable } => BindingSemanticsV1::Runtime { mutable },
                                ModuleBindingSemantics::StaticConstant => BindingSemanticsV1::StaticConstant,
                                ModuleBindingSemantics::Declaration => BindingSemanticsV1::Declaration,
                            },
                            span: span(declaration.range),
                        })
                    })
                    .collect::<Result<_, _>>()?,
                exports,
                imports,
                exposed_children: interface.exposed_children.iter().map(|part| part.as_str().to_owned()).collect(),
                metadata: metadata_out(&interface.metadata, limits)?,
                linked_exports,
                globals: module
                    .bindings
                    .local_globals
                    .iter()
                    .map(|(name, index)| BindingV1 {
                        name: name.to_string(),
                        index: index.0,
                    })
                    .collect(),
                import_bindings: finalized
                    .bindings
                    .imports
                    .iter()
                    .map(|(name, index)| BindingV1 {
                        name: name.to_string(),
                        index: index.0,
                    })
                    .collect(),
                linked_reads: finalized
                    .linked_reads
                    .iter()
                    .map(|read| package_target(read, &local_ids, &stable_by_module, &external_ids))
                    .collect::<Result<_, _>>()?,
                runtime_dependencies: finalized
                    .runtime_dependencies
                    .iter()
                    .map(|dependency| package_module_ref(dependency, &local_ids, &stable_by_module, &external_ids))
                    .collect::<Result<_, _>>()?,
                references,
                runtime_edges,
                topology_parent: node
                    .parent
                    .as_ref()
                    .map(|parent| package_local_id(&local_ids, parent, "topology parent"))
                    .transpose()?,
                topology_children: world
                    .topology()
                    .children
                    .get(id)
                    .into_iter()
                    .flatten()
                    .map(|child| package_local_id(&local_ids, child, "topology child"))
                    .collect::<Result<_, _>>()?,
                interface_fingerprint: interface.fingerprint().raw(),
                linked_interface_fingerprint: module.interface.fingerprint().raw(),
                dependency_fingerprint: crate::fingerprint::linked_dependency_fingerprint(finalized).raw(),
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;

    let semantic_rows = linked
        .graphs
        .semantics
        .nodes()
        .iter()
        .filter(|node| {
            let owner = match node {
                SemanticNodeId::Module(module) | SemanticNodeId::Declaration { module, .. } => module,
            };
            local_ids.contains_key(owner)
        })
        .map(|node| {
            let row_node = package_semantic_row_node(node, &local_ids)?;
            let edges = linked
                .graphs
                .semantics
                .edges_from(node)
                .iter()
                .map(|edge| {
                    if &edge.from != node {
                        return Err(invalid("semantic graph source mismatch"));
                    }
                    Ok(v5::SemanticEdgeV2 {
                        target: package_semantic_target(&edge.to, &local_ids, &stable_by_module, &external_ids)?,
                        kind: semantic_out(edge.kind),
                        span: span(edge.range),
                    })
                })
                .collect::<Result<_, ArtifactError>>()?;
            Ok(v5::SemanticRowV2 { node: row_node, edges })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;

    let mut availability_witnesses = executable
        .runtime_availability_witnesses()
        .iter()
        .map(|witness| {
            let requirement = &witness.requirement;
            let provenance = &requirement.provenance;
            if provenance.consumer != requirement.importer || provenance.target != witness.proof.target || provenance.product != witness.proof.product {
                return Err(invalid("finalized availability witness disagrees with its runtime requirement"));
            }
            if !local_ids.contains_key(&requirement.dependency) {
                if !requirement.dependency.project.is_universe() {
                    return Err(invalid("external package availability witnesses are not supported"));
                }
                if !availability.proofs().any(|proof| proof == &witness.proof) {
                    return Err(invalid("external Universe availability witness is absent from the package image base contract"));
                }
            }
            Ok(v5::RuntimeAvailabilityWitnessV2 {
                importer: package_local_id(&local_ids, &requirement.importer, "availability witness importer")?,
                dependency: package_module_ref(&requirement.dependency, &local_ids, &stable_by_module, &external_ids)?,
                range: span(requirement.range),
                reason: runtime_out(requirement.reason),
                read_target: requirement
                    .read_target
                    .as_ref()
                    .map(|target| package_target(target, &local_ids, &stable_by_module, &external_ids))
                    .transpose()?,
                target: package_availability_target(&witness.proof.target, &local_ids, &stable_by_module, &external_ids)?,
                product: availability_product_out(witness.proof.product),
                producer: availability_producer_out(provenance.producer),
                required_at: availability_timing_out(provenance.timing),
                authority: availability_authority_out(witness.proof.authority),
                available_at: availability_timing_out(witness.proof.available_at),
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    availability_witnesses.sort_by(v5::RuntimeAvailabilityWitnessV2::canonical_cmp);

    // The V5 `entry` is the artifact's ownership root (the package's
    // root module), not the program entry: loaders and the composition
    // planner both key package authority on the empty-path module, and
    // MW5 validation requires the root row to be `entry`. The executable
    // entry (`slotmap.main`, say) belongs to executable-package authority.
    let ownership_root = ModuleId {
        project: executable.entry.project,
        path: ModulePath::root(),
    };
    let mut projected = ModuleWorldV5 {
        entry: package_local_id(&local_ids, &ownership_root, "package root module")?,
        // Upstream package modules are initialized by their own artifacts
        // before this package; only owned modules are ordered here.
        initialization_order: executable
            .initialization_order
            .iter()
            .filter(|module| module.project == executable.entry.project)
            .map(|module| package_local_id(&local_ids, module, "initialization order"))
            .collect::<Result<_, _>>()?,
        modules,
        semantic_rows,
        external_projects: std::mem::take(&mut external_project_set).into_iter().collect(),
        external_modules: external_modules.into_iter().collect(),
        topology_fingerprint: 0,
        availability_witnesses,
        bootstrap_modules: vec![],
        bootstrap_availability: vec![],
    };
    projected.refresh_portable_topology_fingerprint()?;
    projected.validate(limits)?;
    Ok((projected, selector_imports))
}

fn collect_linked_read_modules(read: &LinkedReadSpec, modules: &mut BTreeSet<ModuleId>) {
    match read {
        LinkedReadSpec::Module(module) => {
            modules.insert(module.clone());
        }
        LinkedReadSpec::Binding(symbol) => {
            modules.insert(symbol.module.clone());
        }
    }
}

fn collect_semantic_node_modules(node: &SemanticNodeId, modules: &mut BTreeSet<ModuleId>) {
    match node {
        SemanticNodeId::Module(module) | SemanticNodeId::Declaration { module, .. } => {
            modules.insert(module.clone());
        }
    }
}

fn package_local_id(ids: &BTreeMap<ModuleId, ArtifactModuleId>, module: &ModuleId, position: &str) -> Result<ArtifactModuleId, ArtifactError> {
    ids.get(module)
        .copied()
        .ok_or_else(|| invalid(format!("{position} must reference an owned package module: {module}")))
}

fn package_module_ref(
    module: &ModuleId,
    local_ids: &BTreeMap<ModuleId, ArtifactModuleId>,
    stable_by_module: &BTreeMap<ModuleId, StableModuleRef>,
    external_ids: &BTreeMap<StableModuleRef, telos_compiler_artifact::module_world_v5::ExternalModuleIndex>,
) -> Result<telos_compiler_artifact::module_world_v5::ModuleRefV1, ArtifactError> {
    use telos_compiler_artifact::module_world_v5::ModuleRefV1;

    if let Some(local) = local_ids.get(module) {
        return Ok(ModuleRefV1::Local { module: *local });
    }
    let stable = stable_by_module
        .get(module)
        .ok_or_else(|| invalid(format!("external module identity is absent: {module}")))?;
    let external = external_ids
        .get(stable)
        .copied()
        .ok_or_else(|| invalid(format!("external module index is absent: {stable:?}")))?;
    Ok(ModuleRefV1::External { module: external })
}

fn package_target(
    target: &LinkedReadSpec,
    local_ids: &BTreeMap<ModuleId, ArtifactModuleId>,
    stable_by_module: &BTreeMap<ModuleId, StableModuleRef>,
    external_ids: &BTreeMap<StableModuleRef, telos_compiler_artifact::module_world_v5::ExternalModuleIndex>,
) -> Result<telos_compiler_artifact::module_world_v5::TargetV2, ArtifactError> {
    use telos_compiler_artifact::module_world_v5::TargetV2;

    Ok(match target {
        LinkedReadSpec::Module(module) => TargetV2::Module {
            module: package_module_ref(module, local_ids, stable_by_module, external_ids)?,
        },
        LinkedReadSpec::Binding(symbol) => TargetV2::Binding {
            module: package_module_ref(&symbol.module, local_ids, stable_by_module, external_ids)?,
            name: symbol.name.to_string(),
        },
    })
}

fn package_semantic_target(
    node: &SemanticNodeId,
    local_ids: &BTreeMap<ModuleId, ArtifactModuleId>,
    stable_by_module: &BTreeMap<ModuleId, StableModuleRef>,
    external_ids: &BTreeMap<StableModuleRef, telos_compiler_artifact::module_world_v5::ExternalModuleIndex>,
) -> Result<telos_compiler_artifact::module_world_v5::SemanticNodeV2, ArtifactError> {
    use telos_compiler_artifact::module_world_v5::SemanticNodeV2;

    Ok(match node {
        SemanticNodeId::Module(module) => SemanticNodeV2::Module {
            module: package_module_ref(module, local_ids, stable_by_module, external_ids)?,
        },
        SemanticNodeId::Declaration { module, name } => SemanticNodeV2::Declaration {
            module: package_module_ref(module, local_ids, stable_by_module, external_ids)?,
            name: name.to_string(),
        },
    })
}

fn package_semantic_row_node(node: &SemanticNodeId, local_ids: &BTreeMap<ModuleId, ArtifactModuleId>) -> Result<SemanticNodeV1, ArtifactError> {
    Ok(match node {
        SemanticNodeId::Module(module) => SemanticNodeV1::Module {
            module: package_local_id(local_ids, module, "semantic row node")?,
        },
        SemanticNodeId::Declaration { module, name } => SemanticNodeV1::Declaration {
            module: package_local_id(local_ids, module, "semantic row node")?,
            name: name.to_string(),
        },
    })
}

fn package_availability_target(
    target: &RuntimeRequirementTarget,
    local_ids: &BTreeMap<ModuleId, ArtifactModuleId>,
    stable_by_module: &BTreeMap<ModuleId, StableModuleRef>,
    external_ids: &BTreeMap<StableModuleRef, telos_compiler_artifact::module_world_v5::ExternalModuleIndex>,
) -> Result<telos_compiler_artifact::module_world_v5::TargetV2, ArtifactError> {
    use telos_compiler_artifact::module_world_v5::TargetV2;

    Ok(match target {
        RuntimeRequirementTarget::Module(module) => TargetV2::Module {
            module: package_module_ref(module, local_ids, stable_by_module, external_ids)?,
        },
        RuntimeRequirementTarget::Binding { module, name } => TargetV2::Binding {
            module: package_module_ref(module, local_ids, stable_by_module, external_ids)?,
            name: name.to_string(),
        },
    })
}

fn project_executable_module_world_with_ids(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    limits: &ValidationLimits,
) -> Result<(ModuleWorldV3, BTreeMap<ModuleId, ArtifactModuleId>), ArtifactError> {
    project_executable_module_world_with_ids_impl(world, executable, limits, false)
}

fn project_executable_module_world_with_ids_impl(
    world: &CanonicalExternalModuleWorld,
    executable: &ExecutableLinkedProgram,
    limits: &ValidationLimits,
    selector_aware: bool,
) -> Result<(ModuleWorldV3, BTreeMap<ModuleId, ArtifactModuleId>), ArtifactError> {
    let linked = world.linked();
    if linked.modules.len() != executable.modules.len()
        || linked.modules.keys().any(|module| !executable.modules.contains_key(module))
        || executable.modules.keys().any(|module| !linked.modules.contains_key(module))
    {
        return Err(invalid("formal and finalized executable module closures differ"));
    }
    if linked.entry != executable.entry {
        return Err(invalid("formal and finalized executable entry modules differ"));
    }
    let ids = linked
        .modules
        .keys()
        .enumerate()
        .map(|(index, module)| {
            Ok((
                module.clone(),
                ArtifactModuleId(u32::try_from(index).map_err(|_| invalid("module index exceeds u32"))?),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, ArtifactError>>()?;

    let mut wire = project_module_world_impl(world, limits, selector_aware)?;
    for ((id, _), module_row) in linked.modules.iter().zip(wire.modules.iter_mut()) {
        let finalized = executable.modules.get(id).ok_or_else(|| invalid("finalized executable module is missing"))?;
        module_row.import_bindings = finalized
            .bindings
            .imports
            .iter()
            .map(|(name, slot)| BindingV1 {
                name: name.to_string(),
                index: slot.0,
            })
            .collect();
        module_row.linked_reads = finalized.linked_reads.iter().map(|read| target_out(read, &ids)).collect::<Result<_, _>>()?;
        module_row.runtime_dependencies = finalized
            .runtime_dependencies
            .iter()
            .map(|dependency| portable_id(&ids, dependency))
            .collect::<Result<_, _>>()?;
        module_row.runtime_edges = executable
            .graphs
            .runtime
            .edges_from(id)
            .iter()
            .map(|edge| {
                if &edge.importer != id {
                    return Err(invalid("finalized runtime graph source mismatch"));
                }
                Ok(RuntimeEdgeV1 {
                    dependency: portable_id(&ids, &edge.dependency)?,
                    reason: runtime_out(edge.reason),
                    span: span(edge.range),
                })
            })
            .collect::<Result<_, ArtifactError>>()?;
        module_row.dependency_fingerprint = crate::fingerprint::linked_dependency_fingerprint(finalized).raw();
    }
    wire.entry = portable_id(&ids, &executable.entry)?;
    wire.initialization_order = executable
        .initialization_order
        .iter()
        .map(|module| portable_id(&ids, module))
        .collect::<Result<_, _>>()?;
    wire.refresh_portable_topology_fingerprint()?;

    let mut availability_witnesses = executable
        .runtime_availability_witnesses()
        .iter()
        .map(|witness| {
            let requirement = &witness.requirement;
            let provenance = &requirement.provenance;
            if provenance.consumer != requirement.importer || provenance.target != witness.proof.target || provenance.product != witness.proof.product {
                return Err(invalid("finalized availability witness disagrees with its runtime requirement"));
            }
            Ok(RuntimeAvailabilityWitnessV1 {
                importer: portable_id(&ids, &requirement.importer)?,
                dependency: portable_id(&ids, &requirement.dependency)?,
                range: span(requirement.range),
                reason: runtime_out(requirement.reason),
                read_target: requirement.read_target.as_ref().map(|target| target_out(target, &ids)).transpose()?,
                target: availability_target_out(&witness.proof.target, &ids)?,
                product: availability_product_out(witness.proof.product),
                producer: availability_producer_out(provenance.producer),
                required_at: availability_timing_out(provenance.timing),
                authority: availability_authority_out(witness.proof.authority),
                available_at: availability_timing_out(witness.proof.available_at),
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    availability_witnesses.sort_by(RuntimeAvailabilityWitnessV1::canonical_cmp);
    let projected = ModuleWorldV3::new(wire, availability_witnesses);
    projected.validate(limits)?;
    Ok((projected, ids))
}

fn availability_target_out(target: &RuntimeRequirementTarget, ids: &BTreeMap<ModuleId, ArtifactModuleId>) -> Result<TargetV1, ArtifactError> {
    match target {
        RuntimeRequirementTarget::Module(module) => target_out(&LinkedReadSpec::Module(module.clone()), ids),
        RuntimeRequirementTarget::Binding { module, name } => target_out(
            &LinkedReadSpec::Binding(SymbolId {
                module: module.clone(),
                name: name.clone(),
            }),
            ids,
        ),
    }
}

fn availability_product_out(product: RuntimeRequirementProduct) -> AvailabilityProductV1 {
    match product {
        RuntimeRequirementProduct::CanonicalIdentity => AvailabilityProductV1::CanonicalIdentity,
        RuntimeRequirementProduct::MetadataDescriptor => AvailabilityProductV1::MetadataDescriptor,
        RuntimeRequirementProduct::RuntimeObject => AvailabilityProductV1::RuntimeObject,
        RuntimeRequirementProduct::SourceInitializedValue => AvailabilityProductV1::SourceInitializedValue,
    }
}

fn availability_authority_out(authority: AvailabilityAuthority) -> AvailabilityAuthorityV1 {
    match authority {
        AvailabilityAuthority::SemanticIdentityCatalog => AvailabilityAuthorityV1::SemanticIdentityCatalog,
        AvailabilityAuthority::NativeBindingCatalog => AvailabilityAuthorityV1::NativeBindingCatalog,
        AvailabilityAuthority::NativeModuleMaterialization => AvailabilityAuthorityV1::NativeModuleMaterialization,
        AvailabilityAuthority::SemanticMetadataBundle => AvailabilityAuthorityV1::SemanticMetadataBundle,
        AvailabilityAuthority::CanonicalSourceInitializer => AvailabilityAuthorityV1::CanonicalSourceInitializer,
        AvailabilityAuthority::FullyInitializedUniverse => AvailabilityAuthorityV1::FullyInitializedUniverse,
    }
}

fn availability_timing_out(timing: RuntimeRequirementTiming) -> AvailabilityTimingV1 {
    match timing {
        RuntimeRequirementTiming::BeforeSourceExecution => AvailabilityTimingV1::BeforeSourceExecution,
        RuntimeRequirementTiming::DuringModuleInitializer => AvailabilityTimingV1::DuringModuleInitializer,
        RuntimeRequirementTiming::AfterBootstrap => AvailabilityTimingV1::AfterBootstrap,
    }
}

fn availability_producer_out(producer: RuntimeRequirementProducer) -> AvailabilityRequirementProducerV1 {
    match producer {
        RuntimeRequirementProducer::DeclarationRead => AvailabilityRequirementProducerV1::DeclarationRead,
        RuntimeRequirementProducer::ImportRead => AvailabilityRequirementProducerV1::ImportRead,
        RuntimeRequirementProducer::CompilerGeneratedRead => AvailabilityRequirementProducerV1::CompilerGeneratedRead,
        RuntimeRequirementProducer::CallableOwner => AvailabilityRequirementProducerV1::CallableOwner,
        RuntimeRequirementProducer::PatternOwner => AvailabilityRequirementProducerV1::PatternOwner,
        RuntimeRequirementProducer::ConformanceTypeOwner => AvailabilityRequirementProducerV1::ConformanceTypeOwner,
        RuntimeRequirementProducer::ContextualReceiverRead => AvailabilityRequirementProducerV1::ContextualReceiverRead,
        RuntimeRequirementProducer::MetadataTypeOwner => AvailabilityRequirementProducerV1::MetadataTypeOwner,
        RuntimeRequirementProducer::StaticConstantRead => AvailabilityRequirementProducerV1::StaticConstantRead,
    }
}

/// Borrowed input to native module-authority materialization. This adapter
/// keeps schema compatibility at the read boundary instead of lowering the
/// complete validated wire world into a separately allocated DTO.
#[derive(Clone, Copy)]
enum ModuleWorldRead<'a> {
    #[allow(unused)]
    V4(&'a ModuleWorldV4),
    V5(&'a ModuleWorldV5),
}

#[derive(Clone, Copy)]
enum ModuleReferenceRead {
    Local(ArtifactModuleId),
    External(telos_compiler_artifact::module_world_v5::ExternalModuleIndex),
}

#[derive(Clone, Copy)]
enum TargetRead<'a> {
    Module(ModuleReferenceRead),
    Binding { module: ModuleReferenceRead, name: &'a str },
}

#[derive(Clone, Copy)]
enum UnlinkedTargetRead<'a> {
    Local { name: &'a str },
    ReExport { path: &'a ImportPathV1, remote: &'a str },
    CanonicalDeclaration { module: ModuleReferenceRead, name: &'a str },
}

#[derive(Clone, Copy)]
struct ExportRead<'a> {
    exported_name: &'a str,
    #[allow(unused)]
    internal_name: &'a str,
    target: UnlinkedTargetRead<'a>,
    span: &'a SpanV1,
}

#[derive(Clone, Copy)]
struct LinkedExportRead<'a> {
    name: &'a str,
    target: TargetRead<'a>,
    span: &'a SpanV1,
}

#[derive(Clone, Copy)]
struct ReferenceRead<'a> {
    target: ModuleReferenceRead,
    kind: &'a ReferenceKindV1,
    span: &'a SpanV1,
}

#[derive(Clone, Copy)]
struct RuntimeEdgeRead<'a> {
    dependency: ModuleReferenceRead,
    reason: &'a RuntimeReasonV1,
    span: &'a SpanV1,
}

#[derive(Clone, Copy)]
enum SemanticNodeRead<'a> {
    Module(ModuleReferenceRead),
    Declaration { module: ModuleReferenceRead, name: &'a str },
}

#[derive(Clone, Copy)]
struct SemanticEdgeRead<'a> {
    target: SemanticNodeRead<'a>,
    kind: &'a SemanticEdgeKindV1,
    span: &'a SpanV1,
}

#[derive(Clone, Copy)]
enum ModuleRowRead<'a> {
    V2(&'a ModuleV2),
    V5(&'a telos_compiler_artifact::module_world_v5::ModuleV3),
}

#[derive(Clone, Copy)]
enum SemanticRowRead<'a> {
    V2(&'a SemanticRowV1),
    V5(&'a telos_compiler_artifact::module_world_v5::SemanticRowV2),
}

impl<'a> ModuleWorldRead<'a> {
    fn entry(self) -> ArtifactModuleId {
        match self {
            Self::V4(world) => world.previous.world.entry,
            Self::V5(world) => world.entry,
        }
    }

    fn initialization_order(self) -> &'a [ArtifactModuleId] {
        match self {
            Self::V4(world) => &world.previous.world.initialization_order,
            Self::V5(world) => &world.initialization_order,
        }
    }

    fn external_projects(self) -> &'a [StableProjectRef] {
        match self {
            Self::V4(world) => &world.previous.world.external_projects,
            Self::V5(world) => &world.external_projects,
        }
    }

    fn external_module_count(self) -> usize {
        match self {
            Self::V5(world) => world.external_modules.len(),
            Self::V4(_) => 0,
        }
    }

    fn external_module(self, index: usize) -> Option<&'a StableModuleRef> {
        match self {
            Self::V5(world) => world.external_modules.get(index),
            Self::V4(_) => None,
        }
    }

    fn module_count(self) -> usize {
        match self {
            Self::V4(world) => world.previous.world.modules.len(),
            Self::V5(world) => world.modules.len(),
        }
    }

    fn module(self, index: usize) -> Option<ModuleRowRead<'a>> {
        match self {
            Self::V4(world) => world.previous.world.modules.get(index).map(ModuleRowRead::V2),
            Self::V5(world) => world.modules.get(index).map(ModuleRowRead::V5),
        }
    }

    fn semantic_row_count(self) -> usize {
        match self {
            Self::V4(world) => world.previous.world.semantic_rows.len(),
            Self::V5(world) => world.semantic_rows.len(),
        }
    }

    fn semantic_row(self, index: usize) -> Option<SemanticRowRead<'a>> {
        match self {
            Self::V4(world) => world.previous.world.semantic_rows.get(index).map(SemanticRowRead::V2),
            Self::V5(world) => world.semantic_rows.get(index).map(SemanticRowRead::V5),
        }
    }

    fn portable_topology_fingerprint(self) -> Result<u64, ArtifactError> {
        match self {
            Self::V4(world) => world.previous.world.portable_topology_fingerprint(),
            Self::V5(world) => world.portable_topology_fingerprint(),
        }
    }

    fn topology_fingerprint(self) -> u64 {
        match self {
            Self::V4(world) => world.previous.world.topology_fingerprint,
            Self::V5(world) => world.topology_fingerprint,
        }
    }
}

impl<'a> ModuleRowRead<'a> {
    fn identity(self) -> &'a StableModuleRef {
        match self {
            Self::V2(row) => &row.identity,
            Self::V5(row) => &row.identity,
        }
    }

    fn path(self) -> &'a [String] {
        match self {
            Self::V2(row) => &row.path,
            Self::V5(row) => &row.path,
        }
    }

    fn kind(self) -> &'a ModuleKindV1 {
        match self {
            Self::V2(row) => &row.kind,
            Self::V5(row) => &row.kind,
        }
    }

    fn declarations(self) -> &'a [DeclarationV1] {
        match self {
            Self::V2(row) => &row.declarations,
            Self::V5(row) => &row.declarations,
        }
    }

    fn imports(self) -> &'a [ImportV1] {
        match self {
            Self::V2(row) => &row.imports,
            Self::V5(row) => &row.imports,
        }
    }

    fn exposed_children(self) -> &'a [String] {
        match self {
            Self::V2(row) => &row.exposed_children,
            Self::V5(row) => &row.exposed_children,
        }
    }

    fn metadata(self) -> &'a [MetadataV1] {
        match self {
            Self::V2(row) => &row.metadata,
            Self::V5(row) => &row.metadata,
        }
    }

    fn globals(self) -> &'a [BindingV1] {
        match self {
            Self::V2(row) => &row.globals,
            Self::V5(row) => &row.globals,
        }
    }

    fn import_bindings(self) -> &'a [BindingV1] {
        match self {
            Self::V2(row) => &row.import_bindings,
            Self::V5(row) => &row.import_bindings,
        }
    }

    fn interface_fingerprint(self) -> u64 {
        match self {
            Self::V2(row) => row.interface_fingerprint,
            Self::V5(row) => row.interface_fingerprint,
        }
    }

    fn linked_interface_fingerprint(self) -> u64 {
        match self {
            Self::V2(row) => row.linked_interface_fingerprint,
            Self::V5(row) => row.linked_interface_fingerprint,
        }
    }

    fn dependency_fingerprint(self) -> u64 {
        match self {
            Self::V2(row) => row.dependency_fingerprint,
            Self::V5(row) => row.dependency_fingerprint,
        }
    }

    fn topology_parent(self) -> Option<ArtifactModuleId> {
        match self {
            Self::V2(row) => row.topology_parent,
            Self::V5(row) => row.topology_parent,
        }
    }

    fn topology_children(self) -> &'a [ArtifactModuleId] {
        match self {
            Self::V2(row) => &row.topology_children,
            Self::V5(row) => &row.topology_children,
        }
    }

    fn export_count(self) -> usize {
        match self {
            Self::V2(row) => row.exports.len(),
            Self::V5(row) => row.exports.len(),
        }
    }

    fn export(self, index: usize) -> Option<ExportRead<'a>> {
        match self {
            Self::V2(row) => row.exports.get(index).map(|export| ExportRead {
                exported_name: &export.exported_name,
                internal_name: &export.internal_name,
                target: match &export.target {
                    UnlinkedTargetV1::Local { name } => UnlinkedTargetRead::Local { name },
                    UnlinkedTargetV1::ReExport { path, remote } => UnlinkedTargetRead::ReExport { path, remote },
                    UnlinkedTargetV1::CanonicalDeclaration { module, name } => UnlinkedTargetRead::CanonicalDeclaration {
                        module: ModuleReferenceRead::Local(*module),
                        name,
                    },
                },
                span: &export.span,
            }),
            Self::V5(row) => row.exports.get(index).map(|export| ExportRead {
                exported_name: &export.exported_name,
                internal_name: &export.internal_name,
                target: match &export.target {
                    telos_compiler_artifact::module_world_v5::UnlinkedTargetV2::Local { name } => UnlinkedTargetRead::Local { name },
                    telos_compiler_artifact::module_world_v5::UnlinkedTargetV2::ReExport { path, remote } => UnlinkedTargetRead::ReExport { path, remote },
                    telos_compiler_artifact::module_world_v5::UnlinkedTargetV2::CanonicalDeclaration { module, name } => {
                        UnlinkedTargetRead::CanonicalDeclaration {
                            module: module_reference_read(*module),
                            name,
                        }
                    }
                },
                span: &export.span,
            }),
        }
    }

    fn linked_export_count(self) -> usize {
        match self {
            Self::V2(row) => row.linked_exports.len(),
            Self::V5(row) => row.linked_exports.len(),
        }
    }

    fn linked_export(self, index: usize) -> Option<LinkedExportRead<'a>> {
        match self {
            Self::V2(row) => row.linked_exports.get(index).map(|export| LinkedExportRead {
                name: &export.name,
                target: target_read_v1(&export.target),
                span: &export.span,
            }),
            Self::V5(row) => row.linked_exports.get(index).map(|export| LinkedExportRead {
                name: &export.name,
                target: target_read_v2(&export.target),
                span: &export.span,
            }),
        }
    }

    fn linked_read_count(self) -> usize {
        match self {
            Self::V2(row) => row.linked_reads.len(),
            Self::V5(row) => row.linked_reads.len(),
        }
    }

    fn linked_read(self, index: usize) -> Option<TargetRead<'a>> {
        match self {
            Self::V2(row) => row.linked_reads.get(index).map(target_read_v1),
            Self::V5(row) => row.linked_reads.get(index).map(target_read_v2),
        }
    }

    fn runtime_dependency_count(self) -> usize {
        match self {
            Self::V2(row) => row.runtime_dependencies.len(),
            Self::V5(row) => row.runtime_dependencies.len(),
        }
    }

    fn runtime_dependency(self, index: usize) -> Option<ModuleReferenceRead> {
        match self {
            Self::V2(row) => row.runtime_dependencies.get(index).copied().map(ModuleReferenceRead::Local),
            Self::V5(row) => row.runtime_dependencies.get(index).copied().map(module_reference_read),
        }
    }

    fn reference_count(self) -> usize {
        match self {
            Self::V2(row) => row.references.len(),
            Self::V5(row) => row.references.len(),
        }
    }

    fn reference(self, index: usize) -> Option<ReferenceRead<'a>> {
        match self {
            Self::V2(row) => row.references.get(index).map(|reference| ReferenceRead {
                target: ModuleReferenceRead::Local(reference.target),
                kind: &reference.kind,
                span: &reference.span,
            }),
            Self::V5(row) => row.references.get(index).map(|reference| ReferenceRead {
                target: module_reference_read(reference.target),
                kind: &reference.kind,
                span: &reference.span,
            }),
        }
    }

    fn runtime_edge_count(self) -> usize {
        match self {
            Self::V2(row) => row.runtime_edges.len(),
            Self::V5(row) => row.runtime_edges.len(),
        }
    }

    fn runtime_edge(self, index: usize) -> Option<RuntimeEdgeRead<'a>> {
        match self {
            Self::V2(row) => row.runtime_edges.get(index).map(|edge| RuntimeEdgeRead {
                dependency: ModuleReferenceRead::Local(edge.dependency),
                reason: &edge.reason,
                span: &edge.span,
            }),
            Self::V5(row) => row.runtime_edges.get(index).map(|edge| RuntimeEdgeRead {
                dependency: module_reference_read(edge.dependency),
                reason: &edge.reason,
                span: &edge.span,
            }),
        }
    }
}

fn module_reference_read(reference: telos_compiler_artifact::module_world_v5::ModuleRefV1) -> ModuleReferenceRead {
    use telos_compiler_artifact::module_world_v5::ModuleRefV1;
    match reference {
        ModuleRefV1::Local { module } => ModuleReferenceRead::Local(module),
        ModuleRefV1::External { module } => ModuleReferenceRead::External(module),
    }
}

fn target_read_v1(target: &TargetV1) -> TargetRead<'_> {
    match target {
        TargetV1::Module { module } => TargetRead::Module(ModuleReferenceRead::Local(*module)),
        TargetV1::Binding { module, name } => TargetRead::Binding {
            module: ModuleReferenceRead::Local(*module),
            name,
        },
    }
}

fn target_read_v2(target: &telos_compiler_artifact::module_world_v5::TargetV2) -> TargetRead<'_> {
    use telos_compiler_artifact::module_world_v5::TargetV2;
    match target {
        TargetV2::Module { module } => TargetRead::Module(module_reference_read(*module)),
        TargetV2::Binding { module, name } => TargetRead::Binding {
            module: module_reference_read(*module),
            name,
        },
    }
}

impl<'a> SemanticRowRead<'a> {
    fn node(self) -> SemanticNodeRead<'a> {
        match self {
            Self::V2(row) => semantic_node_read_v1(&row.node),
            Self::V5(row) => semantic_node_read_v1(&row.node),
        }
    }

    fn edge_count(self) -> usize {
        match self {
            Self::V2(row) => row.edges.len(),
            Self::V5(row) => row.edges.len(),
        }
    }

    fn edge(self, index: usize) -> Option<SemanticEdgeRead<'a>> {
        match self {
            Self::V2(row) => row.edges.get(index).map(|edge| SemanticEdgeRead {
                target: semantic_node_read_v1(&edge.target),
                kind: &edge.kind,
                span: &edge.span,
            }),
            Self::V5(row) => row.edges.get(index).map(|edge| SemanticEdgeRead {
                target: semantic_node_read_v2(&edge.target),
                kind: &edge.kind,
                span: &edge.span,
            }),
        }
    }
}

fn semantic_node_read_v1(node: &SemanticNodeV1) -> SemanticNodeRead<'_> {
    match node {
        SemanticNodeV1::Module { module } => SemanticNodeRead::Module(ModuleReferenceRead::Local(*module)),
        SemanticNodeV1::Declaration { module, name } => SemanticNodeRead::Declaration {
            module: ModuleReferenceRead::Local(*module),
            name,
        },
    }
}

fn semantic_node_read_v2(node: &telos_compiler_artifact::module_world_v5::SemanticNodeV2) -> SemanticNodeRead<'_> {
    use telos_compiler_artifact::module_world_v5::SemanticNodeV2;
    match node {
        SemanticNodeV2::Module { module } => SemanticNodeRead::Module(module_reference_read(*module)),
        SemanticNodeV2::Declaration { module, name } => SemanticNodeRead::Declaration {
            module: module_reference_read(*module),
            name,
        },
    }
}

fn module_reference_id(
    locals: &[ModuleId],
    externals: &[ModuleId],
    reference: ModuleReferenceRead,
    allocations: &mut AllocationBudget,
) -> Result<ModuleId, ArtifactError> {
    match reference {
        ModuleReferenceRead::Local(module) => module_id(locals, module, allocations),
        ModuleReferenceRead::External(module) => {
            let index = usize::try_from(module.0).map_err(|_| invalid("external module index exceeds address space"))?;
            let module = externals.get(index).ok_or_else(|| invalid("external module reference is out of range"))?;
            module.clone_with_allocation_budget(allocations).map_err(allocation_error)
        }
    }
}

fn target_read_in(
    target: TargetRead<'_>,
    locals: &[ModuleId],
    externals: &[ModuleId],
    allocations: &mut AllocationBudget,
) -> Result<LinkedReadSpec, ArtifactError> {
    match target {
        TargetRead::Module(module) => Ok(LinkedReadSpec::Module(module_reference_id(locals, externals, module, allocations)?)),
        TargetRead::Binding { module, name } => Ok(LinkedReadSpec::Binding(SymbolId {
            module: module_reference_id(locals, externals, module, allocations)?,
            name: {
                if name.is_empty() {
                    return Err(invalid("empty linked symbol"));
                }
                allocations.boxed_str(name).map_err(allocation_error)?
            },
        })),
    }
}

fn semantic_node_read_in(
    node: SemanticNodeRead<'_>,
    locals: &[ModuleId],
    externals: &[ModuleId],
    allocations: &mut AllocationBudget,
) -> Result<SemanticNodeId, ArtifactError> {
    match node {
        SemanticNodeRead::Module(module) => Ok(SemanticNodeId::Module(module_reference_id(locals, externals, module, allocations)?)),
        SemanticNodeRead::Declaration { module, name } => Ok(SemanticNodeId::Declaration {
            module: module_reference_id(locals, externals, module, allocations)?,
            name: {
                if name.is_empty() {
                    return Err(invalid("empty semantic declaration name"));
                }
                allocations.boxed_str(name).map_err(allocation_error)?
            },
        }),
    }
}

fn module_reference_order_key(reference: ModuleReferenceRead) -> (u8, u32) {
    match reference {
        ModuleReferenceRead::Local(module) => (0, module.0),
        ModuleReferenceRead::External(module) => (1, module.0),
    }
}

fn semantic_node_order_key(node: SemanticNodeRead<'_>) -> ((u8, u32), u8, &str) {
    match node {
        SemanticNodeRead::Module(module) => (module_reference_order_key(module), 0, ""),
        SemanticNodeRead::Declaration { module, name } => (module_reference_order_key(module), 1, name),
    }
}

/// Loads schema-8 package authority against previously admitted prefix modules.
pub fn load_module_world_v8_with_prefix_authority(
    wire: &ModuleWorldV8,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
    projects: Arc<ProjectUniverse>,
    prefix: &dyn ExternalModuleAuthority,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    wire.validate(limits)?;
    let wire_read = ModuleWorldRead::V5(&wire.module_world.module_world);
    let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
    let mut allocations = transaction.child(section_limit);
    if wire_read.portable_topology_fingerprint()? != wire_read.topology_fingerprint() {
        return Err(invalid("portable module topology fingerprint mismatch"));
    }
    let mut external_ids = allocations.vector::<ModuleId>(wire_read.external_module_count()).map_err(allocation_error)?;
    for index in 0..wire_read.external_module_count() {
        let external = wire_read
            .external_module(index)
            .ok_or_else(|| invalid("external module table changed during loading"))?;
        let id = resolve_external_module(external, &projects, limits, &mut allocations)?;
        if !prefix.contains(&id) {
            return Err(invalid(format!("external module {id} is absent from admitted prefix authority")));
        }
        external_ids.push(id);
    }
    let world = load_module_world_inner_with_prefix(
        wire_read,
        limits,
        &mut allocations,
        projects,
        &external_ids,
        Some(prefix),
        Some(&wire.module_world.routes),
        Some(&wire.module_world.route_patterns),
        Some(&wire.linked_routes),
        Some(&wire.selector_imports),
    )?;
    transaction.commit_child(allocations).map_err(ArtifactError::Allocation)?;
    Ok(world)
}

/// Loads schema-8 authority with the caller's project catalog and allocation budget.
pub fn load_module_world_v8_with_project_catalog_and_allocation_budget(
    wire: &ModuleWorldV8,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
    projects: Arc<ProjectUniverse>,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    wire.validate(limits)?;
    let wire_read = ModuleWorldRead::V5(&wire.module_world.module_world);
    let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
    let mut allocations = transaction.child(section_limit);
    if wire_read.portable_topology_fingerprint()? != wire_read.topology_fingerprint() {
        return Err(invalid("portable module topology fingerprint mismatch"));
    }
    let world = load_module_world_inner(
        wire_read,
        limits,
        &mut allocations,
        projects,
        Some(&wire.module_world.routes),
        Some(&wire.module_world.route_patterns),
        Some(&wire.linked_routes),
        Some(&wire.selector_imports),
    )?;
    transaction.commit_child(allocations).map_err(ArtifactError::Allocation)?;
    Ok(world)
}

/// Loads schema-7 module authority directly.
pub fn load_module_world_v7(wire: &ModuleWorldV7, limits: &ValidationLimits) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let budget_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
    let mut allocations = AllocationBudget::new(budget_limit);
    load_module_world_v7_with_project_catalog_and_allocation_budget(wire, limits, &mut allocations, Arc::new(ProjectUniverse::new()))
}

/// Loads schema-7 authority using the caller's cumulative transaction and project catalog.
pub fn load_module_world_v7_with_project_catalog_and_allocation_budget(
    wire: &ModuleWorldV7,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
    projects: Arc<ProjectUniverse>,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let wire_read = ModuleWorldRead::V5(&wire.module_world);
    let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
    let mut allocations = transaction.child(section_limit);
    if wire_read.portable_topology_fingerprint()? != wire_read.topology_fingerprint() {
        return Err(invalid("portable module topology fingerprint mismatch"));
    }
    let world = load_module_world_inner(
        wire_read,
        limits,
        &mut allocations,
        projects,
        Some(&wire.routes),
        Some(&wire.route_patterns),
        None,
        None,
    )?;
    transaction.commit_child(allocations).map_err(ArtifactError::Allocation)?;
    Ok(world)
}

/// Loads schema-7 package authority against previously admitted prefix modules.
pub fn load_module_world_v7_with_prefix_authority(
    wire: &ModuleWorldV7,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
    projects: Arc<ProjectUniverse>,
    prefix: &dyn ExternalModuleAuthority,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let wire_read = ModuleWorldRead::V5(&wire.module_world);
    let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
    let mut allocations = transaction.child(section_limit);
    if wire_read.portable_topology_fingerprint()? != wire_read.topology_fingerprint() {
        return Err(invalid("portable module topology fingerprint mismatch"));
    }
    let mut external_ids = allocations.vector::<ModuleId>(wire_read.external_module_count()).map_err(allocation_error)?;
    for index in 0..wire_read.external_module_count() {
        let external = wire_read
            .external_module(index)
            .ok_or_else(|| invalid("external module table changed during loading"))?;
        let id = resolve_external_module(external, &projects, limits, &mut allocations)?;
        if !prefix.contains(&id) {
            return Err(invalid(format!("external module {id} is absent from admitted prefix authority")));
        }
        external_ids.push(id);
    }
    let world = load_module_world_inner_with_prefix(
        wire_read,
        limits,
        &mut allocations,
        projects,
        &external_ids,
        Some(prefix),
        Some(&wire.routes),
        Some(&wire.route_patterns),
        None,
        None,
    )?;
    transaction.commit_child(allocations).map_err(ArtifactError::Allocation)?;
    Ok(world)
}

/// Loads completed canonical products directly, with no source parsing or linking.
pub fn load_module_world(wire: &ModuleWorldV5, limits: &ValidationLimits) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let budget_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
    let mut allocations = AllocationBudget::new(budget_limit);
    load_module_world_with_allocation_budget(wire, limits, &mut allocations)
}

/// Loads module authority using the caller's cumulative load transaction.
pub fn load_module_world_with_allocation_budget(
    wire: &ModuleWorldV5,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let lifted = ModuleWorldV7::lift_v6(ModuleWorldV6 {
        module_world: wire.clone(),
        function_exports: Vec::new(),
    })?;
    load_module_world_v7_with_project_catalog_and_allocation_budget(&lifted, limits, transaction, Arc::new(ProjectUniverse::new()))
}

/// Loads schema-6 module authority while retaining exact function export routes.
pub fn load_module_world_v6(wire: &ModuleWorldV6, limits: &ValidationLimits) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let budget_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
    let mut allocations = AllocationBudget::new(budget_limit);
    load_module_world_v6_with_project_catalog_and_allocation_budget(wire, limits, &mut allocations, Arc::new(ProjectUniverse::new()))
}

/// Loads schema-6 authority using the caller's cumulative transaction and project catalog.
pub fn load_module_world_v6_with_project_catalog_and_allocation_budget(
    wire: &ModuleWorldV6,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
    projects: Arc<ProjectUniverse>,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let lifted = ModuleWorldV7::lift_v6(wire.clone())?;
    load_module_world_v7_with_project_catalog_and_allocation_budget(&lifted, limits, transaction, projects)
}

/// Loads schema-6 package authority against previously admitted prefix modules.
pub fn load_module_world_v6_with_prefix_authority(
    wire: &ModuleWorldV6,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
    projects: Arc<ProjectUniverse>,
    prefix: &dyn ExternalModuleAuthority,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let lifted = ModuleWorldV7::lift_v6(wire.clone())?;
    load_module_world_v7_with_prefix_authority(&lifted, limits, transaction, projects, prefix)
}

/// Loads the closed V4 module-world schema directly from borrowed wire rows.
pub fn load_module_world_v4_with_allocation_budget(
    wire: &ModuleWorldV4,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let v5 = ModuleWorldV5::from(wire.clone());
    let lifted = ModuleWorldV7::lift_v6(ModuleWorldV6 {
        module_world: v5,
        function_exports: Vec::new(),
    })?;
    load_module_world_v7_with_project_catalog_and_allocation_budget(&lifted, limits, transaction, Arc::new(ProjectUniverse::new()))
}

/// Loads module authority while retaining the validated caller-owned project catalog.
pub fn load_module_world_with_project_catalog_and_allocation_budget(
    wire: &ModuleWorldV5,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
    projects: Arc<ProjectUniverse>,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let lifted = ModuleWorldV7::lift_v6(ModuleWorldV6 {
        module_world: wire.clone(),
        function_exports: Vec::new(),
    })?;
    load_module_world_v7_with_project_catalog_and_allocation_budget(&lifted, limits, transaction, projects)
}

/// Loads one package's module authority against already admitted prefix
/// authority (rule `MW5-M2`).
pub fn load_module_world_with_prefix_authority(
    wire: &ModuleWorldV5,
    limits: &ValidationLimits,
    transaction: &mut AllocationBudget,
    projects: Arc<ProjectUniverse>,
    prefix: &dyn ExternalModuleAuthority,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    let lifted = ModuleWorldV7::lift_v6(ModuleWorldV6 {
        module_world: wire.clone(),
        function_exports: Vec::new(),
    })?;
    load_module_world_v7_with_prefix_authority(&lifted, limits, transaction, projects, prefix)
}

/// Resolves one stable external module row to its native identity.
fn resolve_external_module(
    external: &StableModuleRef,
    projects: &ProjectUniverse,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<ModuleId, ArtifactError> {
    if matches!(external.project, StableProjectRef::Session { .. }) {
        return Err(invalid("session project identity in external module table is not permitted"));
    }
    let project = projects
        .resolve_stable_project(&external.project)
        .ok_or_else(|| invalid(format!("external module project has no exact workspace binding: {:?}", external.project)))?;
    if external.path.len() > limits.max_recursion_depth {
        return Err(invalid("external module path exceeds depth limit"));
    }
    let mut components = allocations.vector::<ModuleComponent>(external.path.len()).map_err(allocation_error)?;
    for part in external.path.iter() {
        ModuleComponent::validate_identifier(part).map_err(invalid)?;
        let boxed = allocations.boxed_str(part).map_err(allocation_error)?;
        components.push(ModuleComponent::from_owned_identifier(boxed).map_err(|_| invalid("invalid identifier"))?);
    }
    let path = ModulePath::from_components(allocations.boxed_slice(components).map_err(allocation_error)?);
    Ok(ModuleId { project, path })
}

fn allocation_error(error: AllocationError) -> ArtifactError {
    ArtifactError::Allocation(error)
}

fn reserve_function_selector_decode(selector: &str, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
    let slot_count = selector
        .split_once('(')
        .and_then(|(_, rest)| rest.strip_suffix(')'))
        .filter(|slots| !slots.is_empty())
        .map_or(0, |slots| slots.bytes().filter(|byte| *byte == b',').count() + 1);
    let vector_capacity = if slot_count == 0 {
        0
    } else {
        slot_count
            .max(4)
            .checked_next_power_of_two()
            .ok_or_else(|| allocation_error(AllocationError::Overflow))?
    };
    let vector_layout =
        std::alloc::Layout::array::<telos_common::selector::SelectorSlot>(vector_capacity).map_err(|_| allocation_error(AllocationError::Overflow))?;
    let boxed_layout =
        std::alloc::Layout::array::<telos_common::selector::SelectorSlot>(slot_count).map_err(|_| allocation_error(AllocationError::Overflow))?;
    let requested = selector
        .len()
        .checked_add(vector_layout.size())
        .and_then(|bytes| bytes.checked_add(boxed_layout.size()))
        .ok_or_else(|| allocation_error(AllocationError::Overflow))?;
    allocations.reserve_bytes(requested).map_err(allocation_error)
}

fn authority_error(error: ModuleAuthorityBuildError) -> ArtifactError {
    match error {
        ModuleAuthorityBuildError::Allocation(error) => allocation_error(error),
        ModuleAuthorityBuildError::Entries(_) | ModuleAuthorityBuildError::SetEntries(_) => invalid("invalid module authority entries"),
    }
}

#[allow(clippy::too_many_arguments)]
fn load_module_world_inner(
    wire: ModuleWorldRead<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
    universe: Arc<ProjectUniverse>,
    routes: Option<&[ModuleRouteV1]>,
    route_patterns: Option<&[RoutePatternV1]>,
    linked_routes: Option<&[LinkedModuleRouteV1]>,
    selector_imports: Option<&[ImportSelectorItemV1]>,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    load_module_world_inner_with_prefix(
        wire,
        limits,
        allocations,
        universe,
        &[],
        None,
        routes,
        route_patterns,
        linked_routes,
        selector_imports,
    )
}

/// Shared loader body. Indices below `wire.modules.len()` name local rows;
/// indices past it name `external_ids` (already proven members of `prefix`).
#[allow(clippy::too_many_arguments)]
fn load_module_world_inner_with_prefix(
    wire: ModuleWorldRead<'_>,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
    universe: Arc<ProjectUniverse>,
    external_ids: &[ModuleId],
    prefix: Option<&dyn ExternalModuleAuthority>,
    routes: Option<&[ModuleRouteV1]>,
    route_patterns: Option<&[RoutePatternV1]>,
    linked_routes: Option<&[LinkedModuleRouteV1]>,
    selector_imports: Option<&[ImportSelectorItemV1]>,
) -> Result<CanonicalExternalModuleWorld, ArtifactError> {
    // Validate external projects
    let external_projects = wire.external_projects();
    for project in external_projects {
        if matches!(project, StableProjectRef::Session { .. }) {
            return Err(invalid("session project identity in external_projects is not permitted"));
        }
    }
    for adjacent in external_projects.windows(2) {
        if adjacent[0] == adjacent[1] {
            return Err(invalid(format!("duplicate external project identity: {:?}", adjacent[0])));
        }
        if adjacent[0] > adjacent[1] {
            return Err(invalid("external projects are not in canonical sorted order"));
        }
    }

    let module_count = wire.module_count();
    if module_count == 0 || module_count > limits.max_modules {
        return Err(invalid("invalid canonical module count"));
    }
    let mut ids = allocations.vector::<ModuleId>(module_count).map_err(allocation_error)?;
    for index in 0..module_count {
        let module = wire.module(index).ok_or_else(|| invalid("module table changed during loading"))?;
        let identity = module.identity();
        let module_path = module.path();
        if matches!(identity.project, StableProjectRef::Session { .. }) {
            return Err(invalid("session project identity in module identity is not permitted"));
        }
        let project = universe
            .resolve_stable_project(&identity.project)
            .ok_or_else(|| invalid(format!("module project has no exact workspace binding: {:?}", identity.project)))?;
        if module_path.len() > limits.max_recursion_depth {
            return Err(invalid("module path exceeds depth limit"));
        }
        if module_path.len() != identity.path.len() || !module_path.iter().zip(identity.path.iter()).all(|(a, b)| a.as_str() == b.as_ref()) {
            return Err(invalid(format!(
                "module path does not match stable module identity: {:?} vs {:?}",
                module_path, identity.path
            )));
        }
        let mut components = allocations.vector::<ModuleComponent>(module_path.len()).map_err(allocation_error)?;
        for part in module_path {
            ModuleComponent::validate_identifier(part).map_err(invalid)?;
            let boxed = allocations.boxed_str(part).map_err(allocation_error)?;
            let comp = ModuleComponent::from_owned_identifier(boxed).map_err(|_| invalid("invalid identifier"))?;
            components.push(comp);
        }
        let boxed_components = allocations.boxed_slice(components).map_err(allocation_error)?;
        let path = ModulePath::from_components(boxed_components);
        let id = ModuleId { project, path };
        if ids.last().is_some_and(|previous| previous >= &id) {
            return Err(invalid("module paths must be unique and sorted"));
        }
        ids.push(id);
    }
    let entry = module_id(&ids, wire.entry(), allocations)?;
    if !entry.path.is_root() {
        return Err(invalid("canonical artifact entry must be its project root module"));
    }
    let mut interfaces_entries = allocations
        .vector::<(ModuleId, Arc<UnlinkedModuleInterface>)>(module_count)
        .map_err(allocation_error)?;
    let mut modules_entries = allocations.vector::<(ModuleId, LinkedModule)>(module_count).map_err(allocation_error)?;
    let mut ref_graph_entries = allocations.vector::<(ModuleId, Vec<ReferenceEdge>)>(module_count).map_err(allocation_error)?;
    let mut runtime_graph_entries = allocations
        .vector::<(ModuleId, Vec<RuntimeDependencyEdge>)>(module_count)
        .map_err(allocation_error)?;
    let mut nodes_entries = allocations.vector::<(ModuleId, TopologyNode)>(module_count).map_err(allocation_error)?;
    let mut children_entries = allocations
        .vector::<(ModuleId, ModuleAuthoritySet<ModuleId>)>(module_count)
        .map_err(allocation_error)?;
    let mut exposed_entries = allocations
        .vector::<(ModuleId, ModuleAuthoritySet<ModuleComponent>)>(module_count)
        .map_err(allocation_error)?;

    for index in 0..module_count {
        let payload = wire.module(index).ok_or_else(|| invalid("module table changed during loading"))?;
        let id = &ids[index];
        let kind = kind_in(payload.kind());
        if id.path.is_root() && kind != ModuleKind::Package {
            return Err(invalid("project root must be a package"));
        }
        ordered_names(payload.declarations().iter().map(|value| value.name.as_str()))?;
        ordered_names((0..payload.export_count()).filter_map(|i| payload.export(i)).map(|value| value.exported_name))?;
        ordered_names(
            (0..payload.linked_export_count())
                .filter_map(|i| payload.linked_export(i))
                .map(|value| value.name),
        )?;
        ordered_names(payload.globals().iter().map(|value| value.name.as_str()))?;
        ordered_names(payload.import_bindings().iter().map(|value| value.name.as_str()))?;
        ordered_names(payload.exposed_children().iter().map(String::as_str))?;

        let mut decl_entries = allocations
            .vector::<(String, DeclarationSurface)>(payload.declarations().len())
            .map_err(allocation_error)?;
        for value in payload.declarations() {
            let key_name = allocations.string(&value.name).map_err(allocation_error)?;
            let surface_name = allocations.string(&value.name).map_err(allocation_error)?;
            decl_entries.push((
                key_name,
                DeclarationSurface {
                    name: surface_name,
                    semantics: match value.semantics {
                        BindingSemanticsV1::Runtime { mutable } => ModuleBindingSemantics::Runtime { mutable },
                        BindingSemanticsV1::StaticConstant => ModuleBindingSemantics::StaticConstant,
                        BindingSemanticsV1::Declaration => ModuleBindingSemantics::Declaration,
                    },
                    range: range(&value.span)?,
                },
            ));
        }
        let declarations = ModuleAuthorityMap::from_budgeted_sorted_entries(decl_entries, allocations).map_err(authority_error)?;

        let (unlinked_routes, unlinked_route_patterns) = if let Some(all_routes) = routes {
            let mut route_entries = allocations
                .vector::<(Selector, UnlinkedModuleRoute)>(all_routes.iter().filter(|r| r.module.0 as usize == index).count())
                .map_err(allocation_error)?;
            for r in all_routes.iter().filter(|r| r.module.0 as usize == index) {
                let public_selector = Selector::try_decode_exact(&r.public_selector).map_err(|_| invalid("invalid selector in module route"))?;
                if public_selector.encode() != r.public_selector {
                    return Err(invalid("route selector is not canonical spelling"));
                }
                reserve_function_selector_decode(&r.public_selector, allocations)?;
                let target = match &r.target {
                    RouteTargetV1::LocalBinding { name, semantics, access } => UnlinkedModuleRouteTarget::LocalBinding {
                        name: allocations.boxed_str(name).map_err(allocation_error)?,
                        semantics: match semantics {
                            BindingSemanticsV1::Runtime { mutable } => ModuleBindingSemantics::Runtime { mutable: *mutable },
                            BindingSemanticsV1::StaticConstant => ModuleBindingSemantics::StaticConstant,
                            BindingSemanticsV1::Declaration => ModuleBindingSemantics::Declaration,
                        },
                        access: match access {
                            BindingAccessV1::Get => ModuleBindingAccess::Get,
                            BindingAccessV1::Set => ModuleBindingAccess::Set,
                        },
                    },
                    RouteTargetV1::LocalFunction { selector } => {
                        let fn_sel = Selector::try_decode_exact(selector).map_err(|_| invalid("invalid function selector"))?;
                        reserve_function_selector_decode(selector, allocations)?;
                        UnlinkedModuleRouteTarget::LocalFunction { selector: fn_sel }
                    }
                    RouteTargetV1::ImportedLocal { local, local_selector } => {
                        let sel = Selector::try_decode_exact(local_selector).map_err(|_| invalid("invalid imported selector"))?;
                        reserve_function_selector_decode(local_selector, allocations)?;
                        UnlinkedModuleRouteTarget::ImportedLocal {
                            local: allocations.boxed_str(local).map_err(allocation_error)?,
                            local_selector: sel,
                        }
                    }
                    RouteTargetV1::ReExport { import_path, remote } => {
                        let parsed_path = parse_import_path(import_path, range(&r.span)?)?;
                        let remote_sel = Selector::try_decode_exact(remote).map_err(|_| invalid("invalid remote selector"))?;
                        reserve_function_selector_decode(remote, allocations)?;
                        UnlinkedModuleRouteTarget::ReExport {
                            path: parsed_path,
                            remote: remote_sel,
                        }
                    }
                    RouteTargetV1::CanonicalBinding {
                        module: target_mod,
                        name,
                        semantics,
                        access,
                    } => UnlinkedModuleRouteTarget::CanonicalBinding {
                        module: module_reference_id(&ids, external_ids, module_reference_read(*target_mod), allocations)?,
                        name: allocations.boxed_str(name).map_err(allocation_error)?,
                        semantics: match semantics {
                            BindingSemanticsV1::Runtime { mutable } => ModuleBindingSemantics::Runtime { mutable: *mutable },
                            BindingSemanticsV1::StaticConstant => ModuleBindingSemantics::StaticConstant,
                            BindingSemanticsV1::Declaration => ModuleBindingSemantics::Declaration,
                        },
                        access: match access {
                            BindingAccessV1::Get => ModuleBindingAccess::Get,
                            BindingAccessV1::Set => ModuleBindingAccess::Set,
                        },
                    },
                    RouteTargetV1::Module { import_path } => {
                        let parsed_path = parse_import_path(import_path, range(&r.span)?)?;
                        UnlinkedModuleRouteTarget::Module { path: parsed_path }
                    }
                };
                route_entries.push((
                    public_selector.clone(),
                    UnlinkedModuleRoute {
                        public_selector,
                        target,
                        range: range(&r.span)?,
                    },
                ));
            }
            let routes_map = ModuleAuthorityMap::from_budgeted_sorted_entries(route_entries, allocations).map_err(authority_error)?;

            let mut patterns = Vec::new();
            if let Some(all_patterns) = route_patterns {
                for pattern in all_patterns.iter().filter(|p| p.module.0 as usize == index) {
                    let parsed_path = parse_import_path(&pattern.import_path, range(&pattern.span)?)?;
                    let remote_pat = SelectorPattern::try_decode_pattern(&pattern.remote).map_err(|_| invalid("invalid remote selector pattern"))?;
                    let public_base = pattern
                        .public_base
                        .as_ref()
                        .map(|b| allocations.boxed_str(b))
                        .transpose()
                        .map_err(allocation_error)?;
                    patterns.push(UnlinkedRoutePatternExport {
                        path: parsed_path,
                        remote: remote_pat,
                        public_base,
                        range: range(&pattern.span)?,
                    });
                }
            }
            (routes_map, patterns)
        } else {
            // Legacy schema: lift payload.exports into getter routes
            let mut route_entries = allocations
                .vector::<(Selector, UnlinkedModuleRoute)>(payload.export_count())
                .map_err(allocation_error)?;
            for export_index in 0..payload.export_count() {
                let value = payload.export(export_index).ok_or_else(|| invalid("export table changed during loading"))?;
                let sel = Selector::getter(value.exported_name).map_err(|_| invalid("invalid getter selector"))?;
                let target = match value.target {
                    UnlinkedTargetRead::Local { name } => {
                        if let Some(decl) = declarations.get(name) {
                            UnlinkedModuleRouteTarget::LocalBinding {
                                name: allocations.boxed_str(name).map_err(allocation_error)?,
                                semantics: decl.semantics,
                                access: ModuleBindingAccess::Get,
                            }
                        } else {
                            let local_sel = Selector::getter(name).map_err(|_| invalid("invalid imported local getter"))?;
                            UnlinkedModuleRouteTarget::ImportedLocal {
                                local: allocations.boxed_str(name).map_err(allocation_error)?,
                                local_selector: local_sel,
                            }
                        }
                    }
                    UnlinkedTargetRead::ReExport { path, remote } => {
                        let parsed_path = path_in(path, allocations)?;
                        let remote_sel = Selector::getter(remote).map_err(|_| invalid("invalid remote getter"))?;
                        UnlinkedModuleRouteTarget::ReExport {
                            path: parsed_path,
                            remote: remote_sel,
                        }
                    }
                    UnlinkedTargetRead::CanonicalDeclaration { module, name } => UnlinkedModuleRouteTarget::CanonicalBinding {
                        module: module_reference_id(&ids, external_ids, module, allocations)?,
                        name: allocations.boxed_str(name).map_err(allocation_error)?,
                        semantics: ModuleBindingSemantics::Declaration,
                        access: ModuleBindingAccess::Get,
                    },
                };
                route_entries.push((
                    sel.clone(),
                    UnlinkedModuleRoute {
                        public_selector: sel,
                        target,
                        range: range(value.span)?,
                    },
                ));
            }
            (
                ModuleAuthorityMap::from_budgeted_sorted_entries(route_entries, allocations).map_err(authority_error)?,
                Vec::new(),
            )
        };

        let mut imports = allocations.vector::<ImportSurface>(payload.imports().len()).map_err(allocation_error)?;
        for (import_index, import) in payload.imports().iter().enumerate() {
            if let Some(selector_rows) = selector_imports {
                imports.push(import_in_with_selector_context(
                    import,
                    Some((
                        u32::try_from(index).map_err(|_| invalid("module index exceeds u32"))?,
                        u32::try_from(import_index).map_err(|_| invalid("import index exceeds u32"))?,
                        selector_rows,
                    )),
                    allocations,
                )?);
            } else {
                imports.push(import_in(import, allocations)?);
            }
        }

        let mut exposed_vec = allocations
            .vector::<ModuleComponent>(payload.exposed_children().len())
            .map_err(allocation_error)?;
        for value in payload.exposed_children() {
            ModuleComponent::validate_identifier(value).map_err(invalid)?;
            let boxed = allocations.boxed_str(value).map_err(allocation_error)?;
            let comp = ModuleComponent::from_owned_identifier(boxed).map_err(|_| invalid("invalid identifier"))?;
            exposed_vec.push(comp);
        }
        let exposed_children = ModuleAuthoritySet::from_budgeted_sorted_entries(exposed_vec, allocations).map_err(authority_error)?;
        if kind != ModuleKind::Package && !exposed_children.is_empty() {
            return Err(invalid("ordinary module cannot expose children"));
        }

        let unlinked_metadata = metadata_in(payload.metadata(), limits, allocations)?;
        for attribute in &unlinked_metadata.attributes {
            if attribute.target
                != match kind {
                    ModuleKind::Module => MetadataTarget::Module,
                    ModuleKind::Package => MetadataTarget::Package,
                }
            {
                return Err(invalid("metadata target differs from module kind"));
            }
        }
        let linked_metadata = metadata_in(payload.metadata(), limits, allocations)?;

        let interface = UnlinkedModuleInterface {
            id: id.clone_with_allocation_budget(allocations).map_err(allocation_error)?,
            kind,
            declarations,
            routes: unlinked_routes,
            route_patterns: unlinked_route_patterns,
            imports,
            exposed_children: exposed_children.clone(),
            metadata: unlinked_metadata,
        };
        let interface_fingerprint = if selector_imports.is_some() {
            crate::fingerprint::interface_fingerprint_v8(&interface).raw()
        } else {
            interface.fingerprint().raw()
        };
        if interface_fingerprint != payload.interface_fingerprint() {
            return Err(invalid("unlinked interface fingerprint mismatch"));
        }

        let mut linked_route_entries = allocations
            .vector::<(Selector, LinkedModuleRoute)>(interface.routes.len().max(payload.linked_export_count()))
            .map_err(allocation_error)?;

        let mut resolved_routes: BTreeMap<Selector, LinkedModuleRoute> = BTreeMap::new();
        if let Some(rows) = linked_routes {
            for row in rows.iter().filter(|row| row.module.0 as usize == index) {
                let selector = Selector::try_decode_exact(&row.public_selector).map_err(|_| invalid("invalid linked route selector"))?;
                reserve_function_selector_decode(&row.public_selector, allocations)?;
                let target = match &row.target {
                    LinkedRouteTargetV1::Binding {
                        module,
                        name,
                        semantics,
                        access,
                    } => LinkedModuleRouteTarget::Binding {
                        symbol: SymbolId {
                            module: module_reference_id(&ids, external_ids, module_reference_read(*module), allocations)?,
                            name: allocations.boxed_str(name).map_err(allocation_error)?,
                        },
                        semantics: match semantics {
                            BindingSemanticsV1::Runtime { mutable } => ModuleBindingSemantics::Runtime { mutable: *mutable },
                            BindingSemanticsV1::StaticConstant => ModuleBindingSemantics::StaticConstant,
                            BindingSemanticsV1::Declaration => ModuleBindingSemantics::Declaration,
                        },
                        access: match access {
                            BindingAccessV1::Get => ModuleBindingAccess::Get,
                            BindingAccessV1::Set => ModuleBindingAccess::Set,
                        },
                    },
                    LinkedRouteTargetV1::Function { module, selector } => {
                        reserve_function_selector_decode(selector, allocations)?;
                        LinkedModuleRouteTarget::Function {
                            module: module_reference_id(&ids, external_ids, module_reference_read(*module), allocations)?,
                            selector: Selector::try_decode_exact(selector).map_err(|_| invalid("invalid linked function selector"))?,
                        }
                    }
                    LinkedRouteTargetV1::Module { module } => {
                        LinkedModuleRouteTarget::Module(module_reference_id(&ids, external_ids, module_reference_read(*module), allocations)?)
                    }
                };
                resolved_routes.insert(
                    selector.clone(),
                    LinkedModuleRoute {
                        public_selector: selector,
                        target,
                        range: range(&row.span)?,
                    },
                );
            }
        } else {
            for (sel, route) in &interface.routes {
                let target = match &route.target {
                    UnlinkedModuleRouteTarget::LocalBinding { name, semantics, access } => LinkedModuleRouteTarget::Binding {
                        symbol: SymbolId {
                            module: id.clone_with_allocation_budget(allocations).map_err(allocation_error)?,
                            name: allocations.boxed_str(name).map_err(allocation_error)?,
                        },
                        semantics: *semantics,
                        access: *access,
                    },
                    UnlinkedModuleRouteTarget::LocalFunction { selector } => LinkedModuleRouteTarget::Function {
                        module: id.clone_with_allocation_budget(allocations).map_err(allocation_error)?,
                        selector: selector.clone(),
                    },
                    UnlinkedModuleRouteTarget::CanonicalBinding {
                        module: target_mod,
                        name,
                        semantics,
                        access,
                    } => LinkedModuleRouteTarget::Binding {
                        symbol: SymbolId {
                            module: target_mod.clone_with_allocation_budget(allocations).map_err(allocation_error)?,
                            name: allocations.boxed_str(name).map_err(allocation_error)?,
                        },
                        semantics: *semantics,
                        access: *access,
                    },
                    UnlinkedModuleRouteTarget::Module { .. } | UnlinkedModuleRouteTarget::ReExport { .. } | UnlinkedModuleRouteTarget::ImportedLocal { .. } => {
                        continue;
                    }
                };
                resolved_routes.insert(
                    sel.clone(),
                    LinkedModuleRoute {
                        public_selector: sel.clone(),
                        target,
                        range: route.range,
                    },
                );
            }

            for export_index in 0..payload.linked_export_count() {
                let value = payload
                    .linked_export(export_index)
                    .ok_or_else(|| invalid("linked export table changed during loading"))?;
                let read_target = target_read_in(value.target, &ids, external_ids, allocations)?;
                let sel = Selector::getter(value.name).map_err(|_| invalid("invalid getter selector"))?;
                let target = match read_target {
                    LinkedReadSpec::Module(module) => LinkedModuleRouteTarget::Module(module),
                    LinkedReadSpec::Binding(symbol) => {
                        let from_route = interface.routes.get(&sel).and_then(|unlinked| match &unlinked.target {
                            UnlinkedModuleRouteTarget::LocalBinding { semantics, access, .. }
                            | UnlinkedModuleRouteTarget::CanonicalBinding { semantics, access, .. } => Some((*semantics, *access)),
                            _ => None,
                        });
                        let (semantics, access) = from_route.unwrap_or_else(|| {
                            // The legacy linked export row carries no semantics, so recover them
                            // from the defining module's own declaration table.
                            let defining = ids
                                .binary_search(&symbol.module)
                                .ok()
                                .and_then(|defining| wire.module(defining))
                                .and_then(|defining| {
                                    defining
                                        .declarations()
                                        .iter()
                                        .find(|declaration| declaration.name.as_str() == &*symbol.name)
                                        .map(|declaration| match declaration.semantics {
                                            BindingSemanticsV1::Runtime { mutable } => ModuleBindingSemantics::Runtime { mutable },
                                            BindingSemanticsV1::StaticConstant => ModuleBindingSemantics::StaticConstant,
                                            BindingSemanticsV1::Declaration => ModuleBindingSemantics::Declaration,
                                        })
                                });
                            (defining.unwrap_or(ModuleBindingSemantics::Declaration), ModuleBindingAccess::Get)
                        });
                        LinkedModuleRouteTarget::Binding { symbol, semantics, access }
                    }
                };
                resolved_routes.insert(
                    sel.clone(),
                    LinkedModuleRoute {
                        public_selector: sel,
                        target,
                        range: range(value.span)?,
                    },
                );
            }
        }

        for (sel, route) in resolved_routes {
            linked_route_entries.push((sel, route));
        }
        let linked_routes = ModuleAuthorityMap::from_budgeted_sorted_entries(linked_route_entries, allocations).map_err(authority_error)?;
        if !interface.routes.keys().all(|sel| linked_routes.contains_key(sel)) {
            return Err(invalid("unlinked and linked public export names disagree"));
        }
        let linked_interface = LinkedModuleInterface {
            module: id.clone_with_allocation_budget(allocations).map_err(allocation_error)?,
            kind,
            routes: linked_routes,
            metadata: linked_metadata,
        };
        if linked_interface.fingerprint().raw() != payload.linked_interface_fingerprint() {
            return Err(invalid(format!("linked interface fingerprint mismatch for module {id:?}")));
        }

        let mut globals_entries = allocations
            .vector::<(Box<str>, GlobalBindingId)>(payload.globals().len())
            .map_err(allocation_error)?;
        for value in payload.globals() {
            let name = allocations.boxed_str(&value.name).map_err(allocation_error)?;
            globals_entries.push((name, GlobalBindingId(value.index)));
        }
        let globals = ModuleAuthorityMap::from_budgeted_sorted_entries(globals_entries, allocations).map_err(authority_error)?;

        let mut import_binding_entries = allocations
            .vector::<(Box<str>, ImportBindingId)>(payload.import_bindings().len())
            .map_err(allocation_error)?;
        for value in payload.import_bindings() {
            let name = allocations.boxed_str(&value.name).map_err(allocation_error)?;
            import_binding_entries.push((name, ImportBindingId(value.index)));
        }
        let import_bindings = ModuleAuthorityMap::from_budgeted_sorted_entries(import_binding_entries, allocations).map_err(authority_error)?;

        let mut linked_reads = allocations.vector::<LinkedReadSpec>(payload.linked_read_count()).map_err(allocation_error)?;
        for target_index in 0..payload.linked_read_count() {
            let target = payload
                .linked_read(target_index)
                .ok_or_else(|| invalid("linked read table changed during loading"))?;
            linked_reads.push(target_read_in(target, &ids, external_ids, allocations)?);
        }

        let mut runtime_dependencies = allocations.vector::<ModuleId>(payload.runtime_dependency_count()).map_err(allocation_error)?;
        for dependency_index in 0..payload.runtime_dependency_count() {
            let value = payload
                .runtime_dependency(dependency_index)
                .ok_or_else(|| invalid("runtime dependency table changed during loading"))?;
            runtime_dependencies.push(module_reference_id(&ids, external_ids, value, allocations)?);
        }

        let linked_module = LinkedModule {
            interface: linked_interface,
            bindings: ModuleBindingLayout {
                local_globals: globals,
                imports: import_bindings,
                import_writes: ModuleAuthorityMap::new(),
            },
            linked_reads,
            runtime_dependencies,
        };
        if crate::fingerprint::linked_dependency_fingerprint(&linked_module).raw() != payload.dependency_fingerprint() {
            return Err(invalid("private linkage fingerprint mismatch"));
        }
        let mut global_indices = allocations.vector::<bool>(payload.globals().len()).map_err(allocation_error)?;
        global_indices.resize(payload.globals().len(), false);
        for value in payload.globals() {
            let index = value.index as usize;
            if index >= payload.globals().len() || global_indices[index] || !interface.declarations.contains_key(&value.name) {
                return Err(invalid("invalid global binding layout"));
            }
            global_indices[index] = true;
        }
        let mut import_indices = allocations.vector::<bool>(payload.linked_read_count()).map_err(allocation_error)?;
        import_indices.resize(payload.linked_read_count(), false);
        for value in payload.import_bindings() {
            let index = value.index as usize;
            if index >= payload.linked_read_count() || import_indices[index] || interface.declarations.contains_key(&value.name) {
                return Err(invalid("invalid import binding layout"));
            }
            import_indices[index] = true;
        }

        let mut ref_edges = allocations.vector::<ReferenceEdge>(payload.reference_count()).map_err(allocation_error)?;
        for edge_index in 0..payload.reference_count() {
            let edge = payload.reference(edge_index).ok_or_else(|| invalid("reference table changed during loading"))?;
            ref_edges.push(ReferenceEdge {
                from: id.clone_with_allocation_budget(allocations).map_err(allocation_error)?,
                to: module_reference_id(&ids, external_ids, edge.target, allocations)?,
                kind: reference_in(edge.kind),
                range: range(edge.span)?,
            });
        }
        ref_graph_entries.push((id.clone_with_allocation_budget(allocations).map_err(allocation_error)?, ref_edges));

        let mut rt_edges = allocations
            .vector::<RuntimeDependencyEdge>(payload.runtime_edge_count())
            .map_err(allocation_error)?;
        for edge_index in 0..payload.runtime_edge_count() {
            let edge = payload
                .runtime_edge(edge_index)
                .ok_or_else(|| invalid("runtime edge table changed during loading"))?;
            rt_edges.push(RuntimeDependencyEdge {
                importer: id.clone_with_allocation_budget(allocations).map_err(allocation_error)?,
                dependency: module_reference_id(&ids, external_ids, edge.dependency, allocations)?,
                reason: runtime_in(edge.reason),
                range: range(edge.span)?,
                provenance: None,
            });
        }
        let mut rt_deps = allocations.vector::<&ModuleId>(rt_edges.len()).map_err(allocation_error)?;
        rt_deps.extend(rt_edges.iter().map(|e| &e.dependency));
        rt_deps.sort();
        rt_deps.dedup();
        if rt_deps.iter().copied().ne(linked_module.runtime_dependencies.iter()) {
            return Err(invalid("runtime graph and linked dependency list disagree"));
        }
        runtime_graph_entries.push((id.clone_with_allocation_budget(allocations).map_err(allocation_error)?, rt_edges));

        let parent = payload.topology_parent().map(|value| module_id(&ids, value, allocations)).transpose()?;
        if !has_expected_topology_parent(id, parent.as_ref()) {
            return Err(invalid("topology parent differs from logical module path"));
        }
        let node_id = id.clone_with_allocation_budget(allocations).map_err(allocation_error)?;
        nodes_entries.push((
            id.clone_with_allocation_budget(allocations).map_err(allocation_error)?,
            TopologyNode {
                module_id: node_id,
                kind,
                source: None,
                project: id.project,
                parent,
            },
        ));

        let mut child_indices = allocations.vector::<u32>(payload.topology_children().len()).map_err(allocation_error)?;
        for value in payload.topology_children() {
            validate_module_id(&ids, *value)?;
            child_indices.push(value.0);
        }
        child_indices.sort_unstable();
        if child_indices.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid("duplicate topology child"));
        }
        if !child_indices.is_empty() {
            let mut child_vec = allocations.vector::<ModuleId>(child_indices.len()).map_err(allocation_error)?;
            for index in child_indices {
                child_vec.push(module_id(&ids, ArtifactModuleId(index), allocations)?);
            }
            let child_set = ModuleAuthoritySet::from_budgeted_sorted_entries(child_vec, allocations).map_err(authority_error)?;
            children_entries.push((id.clone_with_allocation_budget(allocations).map_err(allocation_error)?, child_set));
        }

        if !exposed_children.is_empty() {
            exposed_entries.push((id.clone_with_allocation_budget(allocations).map_err(allocation_error)?, exposed_children));
        }

        let iface_arc = allocations.arc(interface).map_err(allocation_error)?;
        interfaces_entries.push((id.clone_with_allocation_budget(allocations).map_err(allocation_error)?, iface_arc));
        modules_entries.push((id.clone_with_allocation_budget(allocations).map_err(allocation_error)?, linked_module));
    }

    let nodes = ModuleAuthorityMap::from_budgeted_sorted_entries(nodes_entries, allocations).map_err(authority_error)?;
    let children = ModuleAuthorityMap::from_budgeted_sorted_entries(children_entries, allocations).map_err(authority_error)?;
    let exposed = ModuleAuthorityMap::from_budgeted_sorted_entries(exposed_entries, allocations).map_err(authority_error)?;
    let interfaces = ModuleAuthorityMap::from_budgeted_sorted_entries(interfaces_entries, allocations).map_err(authority_error)?;
    let modules = ModuleAuthorityMap::from_budgeted_sorted_entries(modules_entries, allocations).map_err(authority_error)?;
    let references = ReferenceGraph::from_budgeted_sorted_entries(ref_graph_entries, allocations).map_err(authority_error)?;
    let runtime = RuntimeDependencyGraph::from_budgeted_sorted_entries(runtime_graph_entries, allocations).map_err(authority_error)?;

    for (id, node) in &nodes {
        if let Some(parent) = &node.parent {
            if nodes.get(parent).is_none_or(|node| node.kind != ModuleKind::Package) || !children.get(parent).is_some_and(|set| set.contains(id)) {
                return Err(invalid("missing package parent or parent-child edge"));
            }
        }
        if let Some(set) = children.get(id) {
            for child in set {
                if nodes.get(child).and_then(|node| node.parent.as_ref()) != Some(id) {
                    return Err(invalid("topology child parent mismatch"));
                }
            }
        }
        if let Some(set) = exposed.get(id) {
            for component in set {
                let parent_components = id.path.components();
                if !children.get(id).is_some_and(|set| {
                    set.iter().any(|child| {
                        child.project == id.project
                            && child.path.components().len() == parent_components.len() + 1
                            && child.path.components()[..parent_components.len()] == *parent_components
                            && child.path.components().last() == Some(component)
                    })
                }) {
                    return Err(invalid("exposed child is absent from topology"));
                }
            }
        }
    }

    let semantic_row_count = wire.semantic_row_count();
    let mut semantic_node_order = allocations.vector::<usize>(semantic_row_count).map_err(allocation_error)?;
    semantic_node_order.extend(0..semantic_row_count);
    semantic_node_order.sort_unstable_by_key(|index| {
        let row = wire.semantic_row(*index).expect("semantic row index is in range");
        semantic_node_order_key(row.node())
    });
    if semantic_node_order.windows(2).any(|pair| {
        let left = wire.semantic_row(pair[0]).expect("semantic row index is in range");
        let right = wire.semantic_row(pair[1]).expect("semantic row index is in range");
        semantic_node_order_key(left.node()) == semantic_node_order_key(right.node())
    }) {
        return Err(invalid("duplicate semantic graph row"));
    }
    let mut semantic_entries = allocations
        .vector::<(SemanticNodeId, Vec<SemanticEdge>)>(semantic_row_count)
        .map_err(allocation_error)?;
    for row_index in 0..semantic_row_count {
        let row = wire
            .semantic_row(row_index)
            .ok_or_else(|| invalid("semantic row table changed during loading"))?;
        let node = semantic_node_read_in(row.node(), &ids, external_ids, allocations)?;
        let mut edges = allocations.vector::<SemanticEdge>(row.edge_count()).map_err(allocation_error)?;
        for edge_index in 0..row.edge_count() {
            let edge = row.edge(edge_index).ok_or_else(|| invalid("semantic edge table changed during loading"))?;
            edges.push(SemanticEdge {
                from: node.clone_with_allocation_budget(allocations).map_err(allocation_error)?,
                to: semantic_node_read_in(edge.target, &ids, external_ids, allocations)?,
                kind: semantic_in(edge.kind),
                range: range(edge.span)?,
            });
        }
        semantic_entries.push((node, edges));
    }
    let semantics = SemanticGraph::from_budgeted_entries(semantic_entries, allocations).map_err(authority_error)?;
    let graphs = ModuleGraphs {
        references,
        semantics,
        runtime,
    };

    for module in modules.values() {
        for target in &module.linked_reads {
            validate_target(target, &interfaces, prefix)?;
        }
        for route in module.interface.routes.values() {
            match &route.target {
                LinkedModuleRouteTarget::Module(_) => {}
                LinkedModuleRouteTarget::Function { .. } => {}
                LinkedModuleRouteTarget::Binding { symbol, .. } => validate_binding_target(&symbol.module, &symbol.name, &interfaces, prefix)?,
            }
        }
        if let Some(iface) = interfaces.get(&module.interface.module) {
            for route in iface.routes.values() {
                if let UnlinkedModuleRouteTarget::CanonicalBinding { module, name, .. } = &route.target {
                    validate_binding_target(module, name, &interfaces, prefix)?;
                }
            }
        }
    }

    let mut positions = allocations.vector::<Option<usize>>(ids.len()).map_err(allocation_error)?;
    positions.resize(ids.len(), None);
    let mut initialization_order = allocations.vector::<ModuleId>(wire.initialization_order().len()).map_err(allocation_error)?;
    for (pos, &value) in wire.initialization_order().iter().enumerate() {
        let index = value.0 as usize;
        if index >= ids.len() {
            return Err(invalid("out-of-range artifact module reference"));
        }
        if positions[index].is_some() {
            return Err(invalid("duplicate initializer module"));
        }
        positions[index] = Some(pos);
        initialization_order.push(module_id(&ids, value, allocations)?);
    }
    for (index, &pos) in positions.iter().enumerate() {
        if let Some(pos) = pos {
            let id = &ids[index];
            for edge in graphs.runtime.edges_from(id) {
                let dependency = &edge.dependency;
                // A prefix generation is initialized before this artifact.
                if external_ids.contains(dependency) {
                    continue;
                }
                let dep_idx = ids.binary_search(dependency).map_err(|_| invalid("runtime graph dependency is absent"))?;
                match positions[dep_idx] {
                    Some(dep_pos) if dep_pos < pos => {}
                    _ => return Err(invalid("initializer order violates runtime dependency")),
                }
            }
        }
    }

    // Ordering evidence above proves the eager subgraph; validate all modules too.
    validate_runtime_dag(&graphs.runtime, &ids, external_ids, allocations)?;
    let source_modules =
        ModuleAuthorityMap::from_budgeted_sorted_entries(allocations.vector(0).map_err(allocation_error)?, allocations).map_err(authority_error)?;
    let topology = ModuleTopology {
        generation: ResolverGeneration(0),
        fingerprint: ModuleTopology::fingerprint_for_parts(&universe, &nodes, &exposed),
        nodes,
        source_modules,
        children,
        exposed_children: exposed,
    };
    topology.validate_completed(&universe).map_err(invalid)?;
    let linked = allocations
        .arc(LinkedProgram {
            universe,
            modules,
            graphs,
            entry,
            initialization_order,
        })
        .map_err(allocation_error)?;
    let topology = allocations.arc(topology).map_err(allocation_error)?;
    CanonicalExternalModuleWorld::from_parts(linked, interfaces, topology).map_err(invalid)
}
/// Iterative Kahn validation avoids recursive SCC traversal on artifact input.
fn validate_runtime_dag(
    graph: &RuntimeDependencyGraph,
    ids: &[ModuleId],
    external_ids: &[ModuleId],
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    // Edges into prefix generations cannot close a cycle inside this world.
    let local_edges = |id: &ModuleId| graph.edges_from(id).iter().filter(|edge| !external_ids.contains(&edge.dependency)).count();
    let edge_count = ids
        .iter()
        .try_fold(0_usize, |count, id| count.checked_add(local_edges(id)).ok_or(AllocationError::Overflow))
        .map_err(allocation_error)?;
    let mut edges = allocations.vector::<(usize, usize)>(edge_count).map_err(allocation_error)?;
    let mut degrees = allocations.vector::<usize>(ids.len()).map_err(allocation_error)?;
    degrees.resize(ids.len(), 0);
    for (user, id) in ids.iter().enumerate() {
        for edge in graph.edges_from(id).iter().filter(|edge| !external_ids.contains(&edge.dependency)) {
            let dependency = ids.binary_search(&edge.dependency).map_err(|_| invalid("runtime graph dependency is absent"))?;
            degrees[user] = degrees[user].checked_add(1).ok_or(AllocationError::Overflow)?;
            edges.push((dependency, user));
        }
    }
    edges.sort_unstable();

    let offset_count = ids.len().checked_add(1).ok_or(AllocationError::Overflow)?;
    let mut offsets = allocations.vector::<usize>(offset_count).map_err(allocation_error)?;
    offsets.resize(offset_count, 0);
    for &(dependency, _) in &edges {
        offsets[dependency + 1] = offsets[dependency + 1].checked_add(1).ok_or(AllocationError::Overflow)?;
    }
    for index in 0..ids.len() {
        offsets[index + 1] = offsets[index + 1].checked_add(offsets[index]).ok_or(AllocationError::Overflow)?;
    }

    let mut ready = allocations.vector::<usize>(ids.len()).map_err(allocation_error)?;
    ready.extend(degrees.iter().enumerate().filter_map(|(index, degree)| (*degree == 0).then_some(index)));
    let mut processed = 0;
    while let Some(dependency) = ready.pop() {
        processed += 1;
        for &(_, user) in &edges[offsets[dependency]..offsets[dependency + 1]] {
            let degree = degrees.get_mut(user).ok_or_else(|| invalid("runtime graph user is absent"))?;
            *degree = degree.checked_sub(1).ok_or_else(|| invalid("runtime graph degree underflow"))?;
            if *degree == 0 {
                ready.push(user);
            }
        }
    }
    if processed != ids.len() {
        return Err(invalid("cyclic runtime dependency graph"));
    }
    Ok(())
}

fn has_expected_topology_parent(id: &ModuleId, parent: Option<&ModuleId>) -> bool {
    let components = id.path.components();
    match components.split_last() {
        None => parent.is_none(),
        Some((_, expected_components)) => parent.is_some_and(|parent| parent.project == id.project && parent.path.components() == expected_components),
    }
}

fn validate_binding_target(
    module: &ModuleId,
    name: &str,
    interfaces: &ModuleAuthorityMap<ModuleId, Arc<UnlinkedModuleInterface>>,
    prefix: Option<&dyn ExternalModuleAuthority>,
) -> Result<(), ArtifactError> {
    let interface_binding = interfaces
        .get(module)
        .or_else(|| prefix.and_then(|prefix| prefix.interface(module)))
        .is_some_and(|interface| interface.declarations.contains_key(name) || interface.getter_route(name).is_some());
    let catalog_binding = module.project.is_universe()
        && telos_native_meta::UNIVERSE_BINDINGS.iter().any(|binding| {
            binding.name == name
                && binding
                    .key
                    .source_path()
                    .iter()
                    .copied()
                    .eq(module.path.components().iter().map(|component| component.as_str()))
        });
    if !interface_binding && !catalog_binding {
        return Err(invalid(format!("linked binding has no owning declaration: {module:?}::{name}")));
    }
    Ok(())
}

fn validate_target(
    target: &LinkedReadSpec,
    interfaces: &ModuleAuthorityMap<ModuleId, Arc<UnlinkedModuleInterface>>,
    prefix: Option<&dyn ExternalModuleAuthority>,
) -> Result<(), ArtifactError> {
    if let LinkedReadSpec::Binding(symbol) = target {
        validate_binding_target(&symbol.module, &symbol.name, interfaces, prefix)?;
    }
    Ok(())
}

impl CanonicalExternalModuleWorld {
    pub fn encode_artifact(&self, limits: &ValidationLimits) -> Result<Vec<u8>, ArtifactError> {
        let (routes, route_patterns) = project_module_routes(self)?;
        let module_world = ModuleWorldV5::from(project_module_world(self, limits)?);
        let projected = ModuleWorldV7 {
            module_world,
            routes,
            route_patterns,
        };
        projected.validate(limits)?;
        projected.encode()
    }
    pub fn decode_artifact(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let budget_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| allocation_error(AllocationError::Overflow))?;
        let mut allocations = AllocationBudget::new(budget_limit);
        let projected = ModuleWorldV7::decode_any_with_allocation_budget(bytes, limits, &mut allocations)?;
        load_module_world_v7(&projected, limits)
    }
}

#[cfg(test)]
mod allocation_materialization_tests {
    use super::{load_module_world, validate_runtime_dag};
    use crate::graph::{RuntimeDependencyEdge, RuntimeDependencyGraph, RuntimeDependencyReason};
    use crate::identity::{ModuleComponent, ModuleId, ModulePath};
    use std::alloc::Layout;
    use telos_common::range::SourceRange;
    use telos_compiler_artifact::module_world::{
        AliasV1, ArtifactModuleId, BindingV1, ImportPathV1, ImportRootV1, ImportV1, ModuleKindV1, ModuleV2, ModuleWorldV2, SegmentV1, SpanV1,
    };
    use telos_compiler_artifact::{ArtifactError, ValidationError, ValidationLimits};
    use telos_type_meta::allocation::AllocationBudget;
    use telos_type_meta::identity::{StableModuleRef, StableProjectRef};

    fn module(name: &str) -> ModuleId {
        ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier(name).unwrap()]))
    }

    fn add_edge(graph: &mut RuntimeDependencyGraph, importer: &ModuleId, dependency: &ModuleId) {
        graph.add(RuntimeDependencyEdge {
            importer: importer.clone(),
            dependency: dependency.clone(),
            range: SourceRange::default(),
            reason: RuntimeDependencyReason::WholeModuleImport,
            provenance: None,
        });
    }

    fn module_wire(path: Vec<String>) -> ModuleV2 {
        let boxed_path = path.iter().map(|s| s.as_str().into()).collect::<Vec<Box<str>>>().into_boxed_slice();
        ModuleV2 {
            identity: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "universe".into(),
                    version: "0.1.0".into(),
                },
                path: boxed_path,
            },
            path,
            kind: ModuleKindV1::Package,
            declarations: vec![],
            exports: vec![],
            imports: vec![],
            exposed_children: vec![],
            metadata: vec![],
            linked_exports: vec![],
            globals: vec![],
            import_bindings: vec![],
            linked_reads: vec![],
            runtime_dependencies: vec![],
            references: vec![],
            runtime_edges: vec![],
            topology_parent: None,
            topology_children: vec![],
            interface_fingerprint: 0,
            linked_interface_fingerprint: 0,
            dependency_fingerprint: 0,
        }
    }

    fn world(modules: Vec<ModuleV2>) -> ModuleWorldV2 {
        let mut world = ModuleWorldV2 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules,
            semantic_rows: vec![],
            external_projects: vec![],
            topology_fingerprint: 0,
        };
        world
            .refresh_portable_topology_fingerprint()
            .expect("test module world topology should fingerprint");
        world
    }

    fn assert_referential_rejection(world: &ModuleWorldV2, expected: &str) {
        assert!(matches!(
            load_module_world(&telos_compiler_artifact::module_world_v5::ModuleWorldV5::from(world.clone()), &ValidationLimits::default()),
            Err(ArtifactError::Validation(ValidationError::ReferentialIntegrity(message))) if message == expected
        ));
    }

    #[test]
    fn module_world_rejects_invalid_and_duplicate_module_import_identities() {
        let invalid_module = world(vec![module_wire(vec!["bad-name".into()])]);
        assert_referential_rejection(&invalid_module, "invalid character in identifier");

        let duplicate_modules = world(vec![module_wire(vec![]), module_wire(vec![])]);
        assert_referential_rejection(&duplicate_modules, "module paths must be unique and sorted");

        let mut invalid_import = module_wire(vec![]);
        invalid_import.imports.push(ImportV1::Module {
            path: ImportPathV1 {
                root: ImportRootV1::Absolute {
                    segment: SegmentV1 {
                        name: "universe".into(),
                        span: SpanV1 { start: 0, end: 0 },
                    },
                },
                segments: vec![],
                span: SpanV1 { start: 0, end: 0 },
            },
            alias: Some(AliasV1 {
                name: String::new(),
                span: SpanV1 { start: 0, end: 0 },
            }),
            span: SpanV1 { start: 0, end: 0 },
        });
        assert_referential_rejection(&world(vec![invalid_import]), "empty import alias");

        let mut duplicate_import_bindings = module_wire(vec![]);
        duplicate_import_bindings.import_bindings = vec![BindingV1 { name: "item".into(), index: 0 }, BindingV1 { name: "item".into(), index: 1 }];
        assert_referential_rejection(&world(vec![duplicate_import_bindings]), "names must be nonempty, unique, and sorted");
    }

    #[test]
    fn runtime_dag_validation_uses_charged_dense_scratch_and_detects_cycles() {
        let ids = [module("a"), module("b"), module("c")];
        let mut graph = RuntimeDependencyGraph::default();
        for id in &ids {
            graph.add_node(id.clone());
        }
        add_edge(&mut graph, &ids[0], &ids[1]);
        add_edge(&mut graph, &ids[0], &ids[1]);
        add_edge(&mut graph, &ids[1], &ids[2]);

        let mut allocations = AllocationBudget::new(1024);
        validate_runtime_dag(&graph, &ids, &[], &mut allocations).unwrap();
        let expected = Layout::array::<(usize, usize)>(3).unwrap().size()
            + Layout::array::<usize>(ids.len()).unwrap().size()
            + Layout::array::<usize>(ids.len() + 1).unwrap().size()
            + Layout::array::<usize>(ids.len()).unwrap().size();
        assert_eq!(allocations.requested(), expected);

        add_edge(&mut graph, &ids[2], &ids[0]);
        let mut cycle_allocations = AllocationBudget::new(1024);
        assert!(validate_runtime_dag(&graph, &ids, &[], &mut cycle_allocations).is_err());
        assert!(cycle_allocations.requested() > 0);
    }
}

fn reference_out(value: ReferenceKind) -> ReferenceKindV1 {
    match value {
        ReferenceKind::WholeModuleImport => ReferenceKindV1::WholeModuleImport,
        ReferenceKind::SelectiveImport => ReferenceKindV1::SelectiveImport,
        ReferenceKind::ReExport => ReferenceKindV1::ReExport,
        ReferenceKind::InterfaceOnly => ReferenceKindV1::InterfaceOnly,
    }
}
fn reference_in(value: &ReferenceKindV1) -> ReferenceKind {
    match value {
        ReferenceKindV1::WholeModuleImport => ReferenceKind::WholeModuleImport,
        ReferenceKindV1::SelectiveImport => ReferenceKind::SelectiveImport,
        ReferenceKindV1::ReExport => ReferenceKind::ReExport,
        ReferenceKindV1::InterfaceOnly => ReferenceKind::InterfaceOnly,
    }
}

fn semantic_out(value: SemanticEdgeKind) -> SemanticEdgeKindV1 {
    match value {
        SemanticEdgeKind::ModuleInterface => SemanticEdgeKindV1::ModuleInterface,
        SemanticEdgeKind::TypeReference => SemanticEdgeKindV1::TypeReference,
        SemanticEdgeKind::Superclass => SemanticEdgeKindV1::Superclass,
        SemanticEdgeKind::ProtocolReference => SemanticEdgeKindV1::ProtocolReference,
        SemanticEdgeKind::ConstraintReference => SemanticEdgeKindV1::ConstraintReference,
        SemanticEdgeKind::CallbackSignature => SemanticEdgeKindV1::CallbackSignature,
        SemanticEdgeKind::AdtReference => SemanticEdgeKindV1::AdtReference,
    }
}
fn semantic_in(value: &SemanticEdgeKindV1) -> SemanticEdgeKind {
    match value {
        SemanticEdgeKindV1::ModuleInterface => SemanticEdgeKind::ModuleInterface,
        SemanticEdgeKindV1::TypeReference => SemanticEdgeKind::TypeReference,
        SemanticEdgeKindV1::Superclass => SemanticEdgeKind::Superclass,
        SemanticEdgeKindV1::ProtocolReference => SemanticEdgeKind::ProtocolReference,
        SemanticEdgeKindV1::ConstraintReference => SemanticEdgeKind::ConstraintReference,
        SemanticEdgeKindV1::CallbackSignature => SemanticEdgeKind::CallbackSignature,
        SemanticEdgeKindV1::AdtReference => SemanticEdgeKind::AdtReference,
    }
}

fn runtime_out(value: RuntimeDependencyReason) -> RuntimeReasonV1 {
    match value {
        RuntimeDependencyReason::WholeModuleImport => RuntimeReasonV1::WholeModuleImport,
        RuntimeDependencyReason::SelectiveValueImport => RuntimeReasonV1::SelectiveValueImport,
        RuntimeDependencyReason::ReExport => RuntimeReasonV1::ReExport,
        RuntimeDependencyReason::RuntimeDeclarationReference => RuntimeReasonV1::RuntimeDeclarationReference,
    }
}
fn runtime_in(value: &RuntimeReasonV1) -> RuntimeDependencyReason {
    match value {
        RuntimeReasonV1::WholeModuleImport => RuntimeDependencyReason::WholeModuleImport,
        RuntimeReasonV1::SelectiveValueImport => RuntimeDependencyReason::SelectiveValueImport,
        RuntimeReasonV1::ReExport => RuntimeDependencyReason::ReExport,
        RuntimeReasonV1::RuntimeDeclarationReference => RuntimeDependencyReason::RuntimeDeclarationReference,
    }
}

#[cfg(test)]
mod package_entry_authority_tests {
    use super::*;
    use telos_type_meta::fingerprint::Fingerprint128;

    struct NoPackageReceipts;

    impl crate::TrustedPackageResolver for NoPackageReceipts {
        fn package_authority_receipt(&self, _: &StableProjectRef) -> Option<crate::ValidatedPackageAuthorityReceipt> {
            None
        }
    }

    fn wire_with_entry_owner(project: StableProjectRef) -> ModuleWorldV2 {
        ModuleWorldV2 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![],
            modules: vec![ModuleV2 {
                identity: StableModuleRef { project, path: Box::new([]) },
                path: vec![],
                kind: ModuleKindV1::Package,
                declarations: vec![],
                exports: vec![],
                imports: vec![],
                exposed_children: vec![],
                metadata: vec![],
                linked_exports: vec![],
                globals: vec![],
                import_bindings: vec![],
                linked_reads: vec![],
                runtime_dependencies: vec![],
                references: vec![],
                runtime_edges: vec![],
                topology_parent: None,
                topology_children: vec![],
                interface_fingerprint: 0,
                linked_interface_fingerprint: 0,
                dependency_fingerprint: 0,
            }],
            semantic_rows: vec![],
            external_projects: vec![],
            topology_fingerprint: 0,
        }
    }

    #[test]
    fn artifact_header_cannot_claim_foreign_root_through_project_list() {
        let actual = StableProjectRef::Package {
            package: "actual".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([1; 16]),
        };
        let mut wire = wire_with_entry_owner(actual);
        // A forged header's package identity is present in external_projects
        // but does not own the actual entry/root module.
        wire.external_projects.push(StableProjectRef::Package {
            package: "forged".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([2; 16]),
        });
        let header = TeloscPackageIdentity::Package {
            package: "forged".into(),
            version: "1.0.0".into(),
        };
        let error = stage_artifact_project_authorities(
            &ProjectUniverse::new(),
            &telos_compiler_artifact::module_world_v5::ModuleWorldV5::from(wire.clone()),
            &header,
            ArtifactDigest([3; 32]),
            &NoPackageReceipts,
        )
        .unwrap_err();
        assert!(error.to_string().contains("does not own its root entry"), "{error}");
    }

    #[test]
    fn package_artifact_cannot_embed_a_second_project_owner() {
        let owner = StableProjectRef::Package {
            package: "actual".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([1; 16]),
        };
        let mut wire = wire_with_entry_owner(owner.clone());
        let mut foreign = wire.modules[0].clone();
        foreign.identity.project = StableProjectRef::Package {
            package: "dependency".into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([2; 16]),
        };
        wire.modules.push(foreign);
        let header = TeloscPackageIdentity::Package {
            package: "actual".into(),
            version: "1.0.0".into(),
        };
        let error = stage_artifact_project_authorities(
            &ProjectUniverse::new(),
            &telos_compiler_artifact::module_world_v5::ModuleWorldV5::from(wire.clone()),
            &header,
            ArtifactDigest([3; 32]),
            &NoPackageReceipts,
        )
        .unwrap_err();
        assert!(error.to_string().contains("embeds a foreign module owner"), "{error}");
    }

    #[test]
    fn artifact_header_cannot_claim_foreign_builtin_root() {
        let wire = wire_with_entry_owner(StableProjectRef::Builtin {
            namespace: "universe".into(),
            version: "0.1.0".into(),
        });
        let header = TeloscPackageIdentity::Package {
            package: "ordinary".into(),
            version: "1.0.0".into(),
        };
        let error = stage_artifact_project_authorities(
            &ProjectUniverse::new(),
            &telos_compiler_artifact::module_world_v5::ModuleWorldV5::from(wire.clone()),
            &header,
            ArtifactDigest([4; 32]),
            &NoPackageReceipts,
        )
        .unwrap_err();
        assert!(error.to_string().contains("does not own its root entry"), "{error}");
    }

    #[test]
    fn artifact_header_requires_an_entry_module() {
        let mut wire = wire_with_entry_owner(StableProjectRef::Builtin {
            namespace: "universe".into(),
            version: "0.1.0".into(),
        });
        wire.entry = ArtifactModuleId(1);
        let header = TeloscPackageIdentity::Builtin {
            namespace: "universe".into(),
            version: "0.1.0".into(),
        };
        let error = stage_artifact_project_authorities(
            &ProjectUniverse::new(),
            &telos_compiler_artifact::module_world_v5::ModuleWorldV5::from(wire.clone()),
            &header,
            ArtifactDigest([5; 32]),
            &NoPackageReceipts,
        )
        .unwrap_err();
        assert!(error.to_string().contains("entry module is absent"), "{error}");
    }
}
