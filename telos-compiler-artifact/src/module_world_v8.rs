//! Module-world schema 8 persists the linker's final target for each exact route.
//!
//! Schema 7 remains the source-level route and provenance table. Schema 8
//! carries that table unchanged and adds a separate, exact projection of the
//! linked targets needed for source-free materialization.

use crate::codec::{BinaryReader, BinaryWriter};
use crate::module_world::{ArtifactModuleId, BindingSemanticsV1, Decode, ImportItemV1, ImportV1, SpanV1, Wire, invalid, record, tagged};
use crate::module_world_v5::ModuleRefV1;
use crate::module_world_v7::{BindingAccessV1, ModuleWorldV7};
use crate::{ArtifactError, ValidationError, ValidationLimits};
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorSlot, rebase_selector};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};

/// Section schema number of [`ModuleWorldV8`].
pub const MODULE_WORLD_SCHEMA_V8: u32 = 8;

tagged!(LinkedRouteTargetV1 {
    0 => Binding { module: ModuleRefV1, name: String, semantics: BindingSemanticsV1, access: BindingAccessV1 },
    1 => Function { module: ModuleRefV1, selector: String },
    2 => Module { module: ModuleRefV1 },
});

tagged!(LinkedRouteOriginV1 {
    0 => Exact,
    1 => Pattern { pattern_index: u32, remote_selector: String },
});

record!(LinkedModuleRouteV1 {
    module: ArtifactModuleId,
    public_selector: String,
    origin: LinkedRouteOriginV1,
    target: LinkedRouteTargetV1,
    span: SpanV1,
});

tagged!(SelectorBaseV1 {
    0 => Named { name: String },
    1 => Subscript,
});

tagged!(SelectorKindV1 {
    0 => Getter,
    1 => Setter,
    2 => Method,
    3 => SubscriptGet,
    4 => SubscriptSet,
});

tagged!(SelectorPatternKindV1 {
    0 => AnyNamed,
    1 => NamedAccessors,
    2 => AnySubscript,
    3 => Exact { kind: SelectorKindV1 },
});

tagged!(SelectorSlotV1 {
    0 => Positional { span: SpanV1 },
    1 => Label { name: String, span: SpanV1 },
});

tagged!(SelectorSpecV1 {
    0 => Exact {
        base: SelectorBaseV1,
        kind: SelectorKindV1,
        slots: Vec<SelectorSlotV1>,
        base_span: SpanV1,
        span: SpanV1
    },
    1 => Pattern {
        base: SelectorBaseV1,
        kind: SelectorPatternKindV1,
        prefix: Vec<SelectorSlotV1>,
        suffix: Vec<SelectorSlotV1>,
        base_span: SpanV1,
        gap_span: SpanV1,
        span: SpanV1
    },
});

// Selector syntax for one V5 selective-import or re-export item. The common
// item fields remain owned by `ImportV1`; this sidecar adds only the selector
// syntax that the legacy row cannot express.
record!(ImportSelectorItemV1 {
    module: ArtifactModuleId,
    import_index: u32,
    item_index: u32,
    selector: SelectorSpecV1,
});

/// Module world with V7 route provenance and final canonical linked targets.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleWorldV8 {
    /// V7's unlinked route recipes and patterns, preserved without reinterpretation.
    pub module_world: ModuleWorldV7,
    /// Final linker targets, strictly sorted by `(module, Selector)`.
    pub linked_routes: Vec<LinkedModuleRouteV1>,
    /// Selector syntax for every item in each selective import and re-export.
    /// Rows are strictly ordered by `(module, import_index, item_index)`.
    pub selector_imports: Vec<ImportSelectorItemV1>,
}

impl Wire for ModuleWorldV8 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.module_world.write(out)?;
        self.linked_routes.write(out)?;
        self.selector_imports.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                module_world: ModuleWorldV7::read(input)?,
                linked_routes: Vec::<LinkedModuleRouteV1>::read(input)?,
                selector_imports: Vec::<ImportSelectorItemV1>::read(input)?,
            })
        })
    }
}

impl ModuleWorldV8 {
    /// Serializes schema 8.
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut out = BinaryWriter::new();
        out.write_u32(MODULE_WORLD_SCHEMA_V8);
        self.write(&mut out)?;
        Ok(out.into_vec())
    }

    /// Decodes and validates schema 8 under a cumulative allocation budget.
    pub fn decode_with_allocation_budget(bytes: &[u8], limits: &ValidationLimits, transaction: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
        let mut section = transaction.child(section_limit);
        let world = {
            let mut input = Decode {
                reader: BinaryReader::new(bytes),
                limits: *limits,
                allocations: &mut section,
                items_left: limits.max_semantic_entries_per_family,
                depth: 0,
                semantic_world_schema: None,
            };
            let schema = input.reader.read_u32()?;
            if schema != MODULE_WORLD_SCHEMA_V8 {
                return Err(ValidationError::IncompatibleAbi {
                    kind: "module_world_schema",
                    found: schema,
                    expected: MODULE_WORLD_SCHEMA_V8,
                }
                .into());
            }
            let world = Self::read(&mut input)?;
            if input.reader.has_remaining() {
                return Err(invalid("trailing module-world payload bytes"));
            }
            world
        };
        world.validate(limits)?;
        transaction.commit_child(section).map_err(ArtifactError::Allocation)?;
        Ok(world)
    }

    /// Decodes schema 8 with a default section allocation budget.
    pub fn decode(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let mut budget =
            AllocationBudget::new(usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?);
        Self::decode_with_allocation_budget(bytes, limits, &mut budget)
    }

    /// Decodes schema 8, or lifts an older schema for compatibility inspection.
    ///
    /// Older schemas have no final linked-route or selector-import tables, so
    /// a lifted value has both tables empty. Calling [`Self::validate`] rejects
    /// it when those authorities are required; source-free materializers must
    /// validate before consuming route or selector authority.
    pub fn decode_any_with_allocation_budget(bytes: &[u8], limits: &ValidationLimits, transaction: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        let schema = BinaryReader::new(bytes).read_u32()?;
        if schema == MODULE_WORLD_SCHEMA_V8 {
            return Self::decode_with_allocation_budget(bytes, limits, transaction);
        }

        let module_world = ModuleWorldV7::decode_any_with_allocation_budget(bytes, limits, transaction)?;
        Ok(Self {
            module_world,
            linked_routes: Vec::new(),
            selector_imports: Vec::new(),
        })
    }

    /// Validates V7 provenance, exact-route coverage, pattern origins, and linked targets.
    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        self.module_world.validate(limits)?;
        if self.linked_routes.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("linked route table exceeds its item budget"));
        }
        self.validate_selector_imports(limits)?;

        let mut previous_key: Option<(u32, Selector)> = None;
        let mut next_exact_route = 0usize;
        let mut pattern_coverage = vec![false; self.module_world.route_patterns.len()];
        for linked in &self.linked_routes {
            if linked.span.start > linked.span.end {
                return Err(invalid("linked route has a reversed source span"));
            }

            let public_selector = canonical_selector(&linked.public_selector, "linked route selector")?;
            let key = (linked.module.0, public_selector.clone());
            if let Some(previous) = &previous_key {
                if previous >= &key {
                    return Err(invalid("linked routes are not strictly sorted by (module, Selector)"));
                }
            }
            previous_key = Some(key.clone());

            if self.module_world.module_world.modules.get(linked.module.0 as usize).is_none() {
                return Err(invalid("linked route references an absent local module"));
            }

            match &linked.origin {
                LinkedRouteOriginV1::Exact => {
                    let route = self
                        .module_world
                        .routes
                        .get(next_exact_route)
                        .ok_or_else(|| invalid("linked exact route has no V7 exact provenance"))?;
                    let provenance_selector = canonical_selector(&route.public_selector, "V7 route selector")?;
                    if (route.module.0, provenance_selector) != key {
                        return Err(invalid("linked exact route does not match the next V7 exact route"));
                    }
                    next_exact_route += 1;
                }
                LinkedRouteOriginV1::Pattern {
                    pattern_index,
                    remote_selector,
                } => {
                    let index = usize::try_from(*pattern_index).map_err(|_| invalid("linked route pattern index exceeds usize"))?;
                    let pattern = self
                        .module_world
                        .route_patterns
                        .get(index)
                        .ok_or_else(|| invalid("linked route references an absent V7 route pattern"))?;
                    if pattern.module != linked.module {
                        return Err(invalid("linked route pattern belongs to another module"));
                    }

                    let remote_selector = canonical_selector(remote_selector, "pattern remote selector")?;
                    let remote_pattern = SelectorPattern::try_decode_pattern(&pattern.remote).map_err(|_| invalid("V7 route pattern remote is invalid"))?;
                    if !remote_pattern.matches(&remote_selector) {
                        return Err(invalid("pattern remote selector does not match its V7 route pattern"));
                    }

                    let expected_public_selector = match &pattern.public_base {
                        Some(public_base) => {
                            rebase_selector(&remote_selector, public_base).map_err(|_| invalid("V7 route pattern cannot rebase its matched selector"))?
                        }
                        None => remote_selector,
                    };
                    if expected_public_selector != public_selector {
                        return Err(invalid("linked pattern route public selector does not match its V7 pattern"));
                    }

                    if let Some(route) = self.module_world.routes.get(next_exact_route) {
                        let exact_selector = canonical_selector(&route.public_selector, "V7 route selector")?;
                        match (route.module.0, exact_selector).cmp(&key) {
                            std::cmp::Ordering::Less => {
                                return Err(invalid("V7 exact route is missing from linked routes"));
                            }
                            std::cmp::Ordering::Equal => {
                                return Err(invalid("pattern linked route collides with a V7 exact route"));
                            }
                            std::cmp::Ordering::Greater => {}
                        }
                    }
                    pattern_coverage[index] = true;
                }
            }

            self.validate_target(&linked.target, &public_selector)?;
        }

        if next_exact_route != self.module_world.routes.len() {
            return Err(invalid("V7 exact routes do not have linked-route coverage"));
        }
        if pattern_coverage.iter().any(|covered| !covered) {
            return Err(invalid("V7 route pattern has no linked-route projection"));
        }

        Ok(())
    }

    fn validate_selector_imports(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        if self.selector_imports.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("selector import table exceeds its item budget"));
        }

        let mut row_index = 0usize;
        for (module_index, module) in self.module_world.module_world.modules.iter().enumerate() {
            let module_id = ArtifactModuleId(u32::try_from(module_index).map_err(|_| invalid("module index exceeds u32"))?);
            for (import_index, import) in module.imports.iter().enumerate() {
                let import_index = u32::try_from(import_index).map_err(|_| invalid("import index exceeds u32"))?;
                let (items, import_span) = match import {
                    ImportV1::Selective { items, span, .. } | ImportV1::ReExport { items, span, .. } => (items.as_slice(), span),
                    ImportV1::Module { .. } => continue,
                };

                for (item_index, item) in items.iter().enumerate() {
                    let item_index = u32::try_from(item_index).map_err(|_| invalid("import item index exceeds u32"))?;
                    let sidecar = self
                        .selector_imports
                        .get(row_index)
                        .ok_or_else(|| invalid("selector import table is missing an item row"))?;
                    row_index += 1;

                    if (sidecar.module, sidecar.import_index, sidecar.item_index) != (module_id, import_index, item_index) {
                        return Err(invalid("selector import rows do not provide exact ordered coverage"));
                    }
                    validate_import_selector(sidecar, item, import_span)?;
                }
            }
        }

        if row_index != self.selector_imports.len() {
            return Err(invalid("selector import table contains an extra or out-of-order row"));
        }
        Ok(())
    }

    fn validate_target(&self, target: &LinkedRouteTargetV1, public_selector: &Selector) -> Result<(), ArtifactError> {
        match target {
            LinkedRouteTargetV1::Binding {
                module,
                name,
                semantics,
                access,
            } => {
                self.validate_module_ref(*module)?;
                if name.is_empty() {
                    return Err(invalid("linked binding route has an empty target name"));
                }
                let expected_kind = match access {
                    BindingAccessV1::Get => SelectorKind::Getter,
                    BindingAccessV1::Set => SelectorKind::Setter,
                };
                if public_selector.kind != expected_kind {
                    return Err(invalid("linked binding route access does not match its public selector"));
                }
                if *access == BindingAccessV1::Set && !matches!(semantics, BindingSemanticsV1::Runtime { mutable: true }) {
                    return Err(invalid("linked Setter route requires mutable runtime semantics"));
                }
            }
            LinkedRouteTargetV1::Function { module, selector } => {
                self.validate_module_ref(*module)?;
                canonical_selector(selector, "linked function target selector")?;
            }
            LinkedRouteTargetV1::Module { module } => {
                self.validate_module_ref(*module)?;
                if public_selector.kind != SelectorKind::Getter {
                    return Err(invalid("linked module route must use a getter selector"));
                }
            }
        }
        Ok(())
    }

    fn validate_module_ref(&self, module: ModuleRefV1) -> Result<(), ArtifactError> {
        self.module_world
            .module_world
            .module_identity(module)
            .ok_or_else(|| invalid("linked route target references an absent module"))?;
        Ok(())
    }
}

fn validate_import_selector(sidecar: &ImportSelectorItemV1, item: &ImportItemV1, import_span: &SpanV1) -> Result<(), ArtifactError> {
    validate_span(import_span, "selector import declaration")?;
    validate_source_component_span(&item.span, "selector import item")?;
    validate_span_within(&item.span, import_span, "selector import item")?;
    validate_source_component_span(&item.name_span, "selector import name")?;
    validate_span_within(&item.name_span, &item.span, "selector import name")?;

    let selector_span = selector_spec_span(&sidecar.selector);
    validate_source_component_span(selector_span, "selector import selector")?;
    validate_span_within(selector_span, &item.span, "selector import selector")?;
    if let Some(alias) = &item.alias {
        if alias.name.is_empty() {
            return Err(invalid("selector import has an empty common alias"));
        }
        validate_source_component_span(&alias.span, "selector import alias")?;
        validate_span_within(&alias.span, &item.span, "selector import alias")?;
        if alias.span.start < selector_span.end {
            return Err(invalid("selector import alias overlaps its selector syntax"));
        }
    }

    match &sidecar.selector {
        SelectorSpecV1::Exact {
            base,
            kind,
            slots,
            base_span,
            span,
        } => {
            validate_selector_base_agreement(base, base_span, item)?;
            validate_source_component_span(base_span, "exact selector base")?;
            validate_span_within(base_span, span, "exact selector base")?;
            if base_span.start != span.start {
                return Err(invalid("exact selector range does not begin at its base"));
            }
            validate_ordered_slots(slots, base_span.end, None, span, &item.span)?;

            Selector::new(
                selector_base(base),
                selector_kind(kind),
                slots.iter().map(selector_slot).collect::<Vec<_>>().into_boxed_slice(),
            )
            .map_err(|_| invalid("selector import exact syntax is not a valid selector"))?;
        }
        SelectorSpecV1::Pattern {
            base,
            kind,
            prefix,
            suffix,
            base_span,
            gap_span,
            span,
        } => {
            validate_selector_base_agreement(base, base_span, item)?;
            validate_source_component_span(base_span, "selector pattern base")?;
            validate_source_component_span(gap_span, "selector pattern gap")?;
            validate_span_within(base_span, span, "selector pattern base")?;
            validate_span_within(gap_span, span, "selector pattern gap")?;
            if base_span.start != span.start {
                return Err(invalid("selector pattern range does not begin at its base"));
            }
            let prefix_end = validate_ordered_slots(prefix, base_span.end, Some(gap_span.start), span, &item.span)?;
            if prefix_end > gap_span.start {
                return Err(invalid("selector pattern prefix overlaps its gap"));
            }
            validate_ordered_slots(suffix, gap_span.end, None, span, &item.span)?;

            SelectorPattern::new(
                selector_base(base).into(),
                selector_pattern_kind(kind),
                prefix.iter().map(selector_slot).collect::<Vec<_>>().into_boxed_slice(),
                suffix.iter().map(selector_slot).collect::<Vec<_>>().into_boxed_slice(),
                !matches!(kind, SelectorPatternKindV1::NamedAccessors),
            )
            .map_err(|_| invalid("selector import pattern syntax is not a valid selector pattern"))?;
        }
    }

    Ok(())
}

fn selector_spec_span(selector: &SelectorSpecV1) -> &SpanV1 {
    match selector {
        SelectorSpecV1::Exact { span, .. } | SelectorSpecV1::Pattern { span, .. } => span,
    }
}

fn validate_selector_base_agreement(base: &SelectorBaseV1, base_span: &SpanV1, item: &ImportItemV1) -> Result<(), ArtifactError> {
    match base {
        SelectorBaseV1::Named { name } => {
            if name != &item.name {
                return Err(invalid("selector import base disagrees with its common imported name"));
            }
            if base_span != &item.name_span {
                return Err(invalid("selector import base range disagrees with its common name range"));
            }
        }
        SelectorBaseV1::Subscript => {}
    }
    Ok(())
}

fn validate_ordered_slots(
    slots: &[SelectorSlotV1],
    mut previous_end: u64,
    before: Option<u64>,
    selector_span: &SpanV1,
    item_span: &SpanV1,
) -> Result<u64, ArtifactError> {
    for slot in slots {
        let slot_span = match slot {
            SelectorSlotV1::Positional { span } | SelectorSlotV1::Label { span, .. } => span,
        };
        validate_source_component_span(slot_span, "selector slot")?;
        validate_span_within(slot_span, selector_span, "selector slot")?;
        validate_span_within(slot_span, item_span, "selector slot")?;
        if slot_span.start < previous_end || before.is_some_and(|limit| slot_span.end > limit) {
            return Err(invalid("selector slot ranges are not in source order"));
        }
        previous_end = slot_span.end;
    }
    Ok(previous_end)
}

fn validate_span(span: &SpanV1, label: &str) -> Result<(), ArtifactError> {
    if span.start > span.end {
        return Err(invalid(format!("{label} has a reversed source span")));
    }
    Ok(())
}

fn validate_source_component_span(span: &SpanV1, label: &str) -> Result<(), ArtifactError> {
    validate_span(span, label)?;
    if span.start == span.end {
        return Err(invalid(format!("{label} has an empty source span")));
    }
    Ok(())
}

fn validate_span_within(span: &SpanV1, outer: &SpanV1, label: &str) -> Result<(), ArtifactError> {
    validate_span(span, label)?;
    validate_span(outer, label)?;
    if span.start < outer.start || span.end > outer.end {
        return Err(invalid(format!("{label} source span escapes its parent")));
    }
    Ok(())
}

fn selector_base(base: &SelectorBaseV1) -> SelectorBase {
    match base {
        SelectorBaseV1::Named { name } => SelectorBase::Named(name.clone()),
        SelectorBaseV1::Subscript => SelectorBase::Subscript,
    }
}

fn selector_kind(kind: &SelectorKindV1) -> SelectorKind {
    match kind {
        SelectorKindV1::Getter => SelectorKind::Getter,
        SelectorKindV1::Setter => SelectorKind::Setter,
        SelectorKindV1::Method => SelectorKind::Method,
        SelectorKindV1::SubscriptGet => SelectorKind::SubscriptGet,
        SelectorKindV1::SubscriptSet => SelectorKind::SubscriptSet,
    }
}

fn selector_pattern_kind(kind: &SelectorPatternKindV1) -> SelectorKindPattern {
    match kind {
        SelectorPatternKindV1::AnyNamed => SelectorKindPattern::AnyNamed,
        SelectorPatternKindV1::NamedAccessors => SelectorKindPattern::NamedAccessors,
        SelectorPatternKindV1::AnySubscript => SelectorKindPattern::AnySubscript,
        SelectorPatternKindV1::Exact { kind } => SelectorKindPattern::Exact(selector_kind(kind)),
    }
}

fn selector_slot(slot: &SelectorSlotV1) -> SelectorSlot {
    match slot {
        SelectorSlotV1::Positional { .. } => SelectorSlot::Positional,
        SelectorSlotV1::Label { name, .. } => SelectorSlot::Label(name.clone()),
    }
}

fn canonical_selector(text: &str, label: &str) -> Result<Selector, ArtifactError> {
    let selector = Selector::try_decode_exact(text).map_err(|_| invalid(format!("{label} is not canonical exact syntax")))?;
    if selector.encode() != text {
        return Err(invalid(format!("{label} is not canonical spelling")));
    }
    Ok(selector)
}

/// Returns the schema number used by the immediately preceding module world.
pub const fn preceding_schema() -> u32 {
    crate::module_world_v7::MODULE_WORLD_SCHEMA_V7
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module_world::ModuleKindV1;
    use crate::module_world_v5::{ModuleV3, ModuleWorldV5};
    use crate::module_world_v7::{ModuleRouteV1, RoutePatternV1, RouteTargetV1};
    use telos_type_meta::fingerprint::Fingerprint128;
    use telos_type_meta::identity::{StableModuleRef, StableProjectRef};

    fn world_with_routes() -> ModuleWorldV8 {
        let identity = StableModuleRef {
            project: StableProjectRef::Package {
                package: "example".into(),
                version: "1.0.0".into(),
                artifact_fingerprint: Fingerprint128([3; 16]),
            },
            path: Box::new([]),
        };
        let module = ModuleV3 {
            identity,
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
        };
        let mut module_world = ModuleWorldV5 {
            entry: ArtifactModuleId(0),
            initialization_order: vec![ArtifactModuleId(0)],
            modules: vec![module],
            semantic_rows: vec![],
            external_projects: vec![],
            external_modules: vec![],
            topology_fingerprint: 0,
            availability_witnesses: vec![],
            bootstrap_modules: vec![],
            bootstrap_availability: vec![],
        };
        module_world.refresh_portable_topology_fingerprint().unwrap();

        ModuleWorldV8 {
            module_world: ModuleWorldV7 {
                module_world,
                routes: vec![
                    ModuleRouteV1 {
                        module: ArtifactModuleId(0),
                        public_selector: "bar".into(),
                        target: RouteTargetV1::LocalBinding {
                            name: "bar".into(),
                            semantics: BindingSemanticsV1::Declaration,
                            access: BindingAccessV1::Get,
                        },
                        span: SpanV1 { start: 1, end: 10 },
                    },
                    ModuleRouteV1 {
                        module: ArtifactModuleId(0),
                        public_selector: "parse(_)".into(),
                        target: RouteTargetV1::LocalFunction { selector: "parse(_)".into() },
                        span: SpanV1 { start: 15, end: 30 },
                    },
                ],
                route_patterns: vec![],
            },
            linked_routes: vec![
                LinkedModuleRouteV1 {
                    module: ArtifactModuleId(0),
                    public_selector: "bar".into(),
                    origin: LinkedRouteOriginV1::Exact,
                    target: LinkedRouteTargetV1::Binding {
                        module: ModuleRefV1::Local { module: ArtifactModuleId(0) },
                        name: "bar".into(),
                        semantics: BindingSemanticsV1::Declaration,
                        access: BindingAccessV1::Get,
                    },
                    span: SpanV1 { start: 2, end: 9 },
                },
                LinkedModuleRouteV1 {
                    module: ArtifactModuleId(0),
                    public_selector: "parse(_)".into(),
                    origin: LinkedRouteOriginV1::Exact,
                    target: LinkedRouteTargetV1::Function {
                        module: ModuleRefV1::Local { module: ArtifactModuleId(0) },
                        selector: "parse(_)".into(),
                    },
                    span: SpanV1 { start: 16, end: 29 },
                },
            ],
            selector_imports: vec![],
        }
    }

    fn span(start: u64, end: u64) -> SpanV1 {
        SpanV1 { start, end }
    }

    fn sample_import_path() -> crate::module_world::ImportPathV1 {
        use crate::module_world::{ImportRootV1, SegmentV1};

        crate::module_world::ImportPathV1 {
            root: ImportRootV1::Absolute {
                segment: SegmentV1 {
                    name: "provider".into(),
                    span: span(0, 8),
                },
            },
            segments: vec![],
            span: span(0, 8),
        }
    }

    fn import_selector(import_index: u32, item_index: u32, selector: SelectorSpecV1) -> ImportSelectorItemV1 {
        ImportSelectorItemV1 {
            module: ArtifactModuleId(0),
            import_index,
            item_index,
            selector,
        }
    }

    fn world_with_selector_imports() -> ModuleWorldV8 {
        use crate::module_world::{AliasV1, ImportItemV1};

        let mut world = world_with_routes();
        {
            let module = &mut world.module_world.module_world.modules[0];
            module.imports = vec![
                ImportV1::Selective {
                    path: sample_import_path(),
                    items: vec![
                        ImportItemV1 {
                            name: "value".into(),
                            name_span: span(100, 105),
                            alias: None,
                            span: span(100, 105),
                        },
                        ImportItemV1 {
                            name: "write".into(),
                            name_span: span(110, 115),
                            alias: Some(AliasV1 {
                                name: "setWrite".into(),
                                span: span(120, 128),
                            }),
                            span: span(110, 128),
                        },
                        ImportItemV1 {
                            name: "parse".into(),
                            name_span: span(130, 135),
                            alias: None,
                            span: span(130, 146),
                        },
                        ImportItemV1 {
                            name: "run".into(),
                            name_span: span(150, 153),
                            alias: None,
                            span: span(150, 168),
                        },
                        ImportItemV1 {
                            name: "index".into(),
                            name_span: span(178, 179),
                            alias: None,
                            span: span(178, 190),
                        },
                    ],
                    span: span(90, 200),
                },
                ImportV1::ReExport {
                    path: sample_import_path(),
                    items: vec![ImportItemV1 {
                        name: "subscript".into(),
                        name_span: span(210, 219),
                        alias: None,
                        span: span(210, 236),
                    }],
                    span: span(205, 245),
                },
            ];
        }
        world.selector_imports = vec![
            import_selector(
                0,
                0,
                SelectorSpecV1::Exact {
                    base: SelectorBaseV1::Named { name: "value".into() },
                    kind: SelectorKindV1::Getter,
                    slots: vec![],
                    base_span: span(100, 105),
                    span: span(100, 105),
                },
            ),
            import_selector(
                0,
                1,
                SelectorSpecV1::Exact {
                    base: SelectorBaseV1::Named { name: "write".into() },
                    kind: SelectorKindV1::Setter,
                    slots: vec![],
                    base_span: span(110, 115),
                    span: span(110, 118),
                },
            ),
            import_selector(
                0,
                2,
                SelectorSpecV1::Exact {
                    base: SelectorBaseV1::Named { name: "parse".into() },
                    kind: SelectorKindV1::Method,
                    slots: vec![
                        SelectorSlotV1::Positional { span: span(136, 137) },
                        SelectorSlotV1::Label {
                            name: "to".into(),
                            span: span(139, 144),
                        },
                    ],
                    base_span: span(130, 135),
                    span: span(130, 146),
                },
            ),
            import_selector(
                0,
                3,
                SelectorSpecV1::Pattern {
                    base: SelectorBaseV1::Named { name: "run".into() },
                    kind: SelectorPatternKindV1::Exact { kind: SelectorKindV1::Method },
                    prefix: vec![SelectorSlotV1::Positional { span: span(155, 156) }],
                    suffix: vec![SelectorSlotV1::Label {
                        name: "tail".into(),
                        span: span(162, 166),
                    }],
                    base_span: span(150, 153),
                    gap_span: span(158, 161),
                    span: span(150, 168),
                },
            ),
            import_selector(
                0,
                4,
                SelectorSpecV1::Exact {
                    base: SelectorBaseV1::Subscript,
                    kind: SelectorKindV1::SubscriptGet,
                    slots: vec![
                        SelectorSlotV1::Positional { span: span(181, 182) },
                        SelectorSlotV1::Label {
                            name: "key".into(),
                            span: span(184, 187),
                        },
                    ],
                    base_span: span(178, 179),
                    span: span(178, 190),
                },
            ),
            import_selector(
                1,
                0,
                SelectorSpecV1::Pattern {
                    base: SelectorBaseV1::Subscript,
                    kind: SelectorPatternKindV1::AnySubscript,
                    prefix: vec![SelectorSlotV1::Positional { span: span(224, 225) }],
                    suffix: vec![],
                    base_span: span(220, 221),
                    gap_span: span(228, 231),
                    span: span(220, 236),
                },
            ),
        ];
        world.module_world.module_world.refresh_portable_topology_fingerprint().unwrap();
        world
    }

    #[test]
    fn module_world_v8_round_trips_separate_provenance_and_linked_targets() {
        let world = world_with_routes();
        let limits = ValidationLimits::default();
        let bytes = world.encode().expect("schema 8 encodes");
        assert_eq!(u32::from_le_bytes(bytes[0..4].try_into().unwrap()), MODULE_WORLD_SCHEMA_V8);
        assert_eq!(ModuleWorldV8::decode(&bytes, &limits).expect("schema 8 decodes"), world);
    }

    #[test]
    fn module_world_v8_selector_imports_round_trip_exact_pattern_and_subscript_syntax() {
        let world = world_with_selector_imports();
        let limits = ValidationLimits::default();
        world.validate(&limits).expect("selector import sidecar is complete and canonical");

        let bytes = world.encode().expect("schema 8 encodes");
        assert_eq!(ModuleWorldV8::decode(&bytes, &limits).expect("schema 8 decodes"), world);
    }

    #[test]
    fn module_world_v8_rejects_malformed_selector_import_wire_rows() {
        let limits = ValidationLimits::default();
        let mut missing = world_with_selector_imports();
        missing.selector_imports.pop();

        let mut duplicate = world_with_selector_imports();
        duplicate.selector_imports[1].item_index = 0;

        let mut unsorted = world_with_selector_imports();
        unsorted.selector_imports.swap(0, 1);

        let mut bad_coordinate = world_with_selector_imports();
        bad_coordinate.selector_imports[0].import_index = 4;

        let mut bad_base = world_with_selector_imports();
        bad_base.selector_imports[0].selector = SelectorSpecV1::Exact {
            base: SelectorBaseV1::Named { name: "other".into() },
            kind: SelectorKindV1::Getter,
            slots: vec![],
            base_span: span(100, 105),
            span: span(100, 105),
        };

        let mut bad_name_range = world_with_selector_imports();
        if let SelectorSpecV1::Exact { base_span, .. } = &mut bad_name_range.selector_imports[0].selector {
            *base_span = span(101, 105);
        }

        let mut bad_component_range = world_with_selector_imports();
        if let SelectorSpecV1::Exact { slots, .. } = &mut bad_component_range.selector_imports[2].selector {
            if let SelectorSlotV1::Positional { span: component_span } = &mut slots[0] {
                *component_span = span(145, 147);
            }
        }

        let mut invalid_selector_shape = world_with_selector_imports();
        if let SelectorSpecV1::Exact { kind, .. } = &mut invalid_selector_shape.selector_imports[0].selector {
            *kind = SelectorKindV1::SubscriptGet;
        }

        let mut bad_pattern_gap = world_with_selector_imports();
        if let SelectorSpecV1::Pattern { gap_span, .. } = &mut bad_pattern_gap.selector_imports[3].selector {
            *gap_span = span(167, 170);
        }

        let mut empty_slot_range = world_with_selector_imports();
        if let SelectorSpecV1::Exact { slots, .. } = &mut empty_slot_range.selector_imports[2].selector {
            if let SelectorSlotV1::Positional { span: component_span } = &mut slots[0] {
                *component_span = span(136, 136);
            }
        }

        let mut bad_alias_range = world_with_selector_imports();
        if let ImportV1::Selective { items, .. } = &mut bad_alias_range.module_world.module_world.modules[0].imports[0] {
            items[1].alias.as_mut().unwrap().span = span(127, 130);
        }

        for malformed in [
            missing,
            duplicate,
            unsorted,
            bad_coordinate,
            bad_base,
            bad_name_range,
            bad_component_range,
            invalid_selector_shape,
            bad_pattern_gap,
            empty_slot_range,
            bad_alias_range,
        ] {
            let bytes = malformed.encode().expect("malformed fixture still serializes");
            assert!(ModuleWorldV8::decode(&bytes, &limits).is_err());
        }
    }

    #[test]
    fn module_world_v8_legacy_decode_does_not_infer_selector_import_rows() {
        let legacy = world_with_selector_imports().module_world;
        let bytes = legacy.encode().expect("schema 7 encodes");
        let limits = ValidationLimits::default();
        let mut budget = AllocationBudget::new(usize::try_from(limits.max_decoded_section_bytes).unwrap());
        let lifted = ModuleWorldV8::decode_any_with_allocation_budget(&bytes, &limits, &mut budget).expect("schema 7 remains decodable for inspection");

        assert!(lifted.selector_imports.is_empty());
        assert!(lifted.validate(&limits).is_err());
    }

    #[test]
    fn module_world_v8_requires_sorted_unique_exact_route_keys() {
        let limits = ValidationLimits::default();

        let mut missing = world_with_routes();
        missing.linked_routes.pop();
        assert!(missing.validate(&limits).is_err());

        let mut duplicate = world_with_routes();
        duplicate.linked_routes[1].public_selector = "bar".into();
        assert!(duplicate.validate(&limits).is_err());

        let mut unsorted = world_with_routes();
        unsorted.linked_routes.swap(0, 1);
        assert!(unsorted.validate(&limits).is_err());
    }

    #[test]
    fn module_world_v8_keeps_legacy_decode_but_rejects_missing_link_authority_on_validation() {
        let legacy = world_with_routes().module_world;
        let bytes = legacy.encode().expect("schema 7 encodes");
        let limits = ValidationLimits::default();
        let mut budget = AllocationBudget::new(usize::try_from(limits.max_decoded_section_bytes).unwrap());
        let lifted = ModuleWorldV8::decode_any_with_allocation_budget(&bytes, &limits, &mut budget).expect("schema 7 remains decodable");

        assert!(lifted.linked_routes.is_empty());
        assert!(lifted.validate(&limits).is_err());
    }

    fn world_with_pattern_route() -> ModuleWorldV8 {
        let mut world = world_with_routes();
        world.module_world.routes.clear();
        world.module_world.route_patterns = vec![RoutePatternV1 {
            module: ArtifactModuleId(0),
            import_path: "base".into(),
            remote: "run(...)".into(),
            public_base: Some("parse".into()),
            span: SpanV1 { start: 1, end: 15 },
        }];
        world.linked_routes = vec![LinkedModuleRouteV1 {
            module: ArtifactModuleId(0),
            public_selector: "parse(_)".into(),
            origin: LinkedRouteOriginV1::Pattern {
                pattern_index: 0,
                remote_selector: "run(_)".into(),
            },
            target: LinkedRouteTargetV1::Function {
                module: ModuleRefV1::Local { module: ArtifactModuleId(0) },
                selector: "run(_)".into(),
            },
            span: SpanV1 { start: 2, end: 14 },
        }];
        world
    }

    #[test]
    fn module_world_v8_validates_pattern_origin_and_round_trips_expanded_route() {
        let world = world_with_pattern_route();
        let limits = ValidationLimits::default();
        world.validate(&limits).expect("pattern origin is authoritative");

        let bytes = world.encode().expect("schema 8 encodes");
        assert_eq!(ModuleWorldV8::decode(&bytes, &limits).expect("schema 8 decodes"), world);
    }

    #[test]
    fn module_world_v8_rejects_invalid_pattern_origin() {
        let limits = ValidationLimits::default();

        let mut bad_index = world_with_pattern_route();
        bad_index.linked_routes[0].origin = LinkedRouteOriginV1::Pattern {
            pattern_index: 4,
            remote_selector: "run(_)".into(),
        };
        assert!(bad_index.validate(&limits).is_err());

        let mut bad_remote = world_with_pattern_route();
        bad_remote.linked_routes[0].origin = LinkedRouteOriginV1::Pattern {
            pattern_index: 0,
            remote_selector: "other(_)".into(),
        };
        assert!(bad_remote.validate(&limits).is_err());

        let mut bad_public = world_with_pattern_route();
        bad_public.linked_routes[0].public_selector = "other(_)".into();
        assert!(bad_public.validate(&limits).is_err());
    }

    #[test]
    fn module_world_v8_rejects_missing_linked_target_modules() {
        let mut world = world_with_routes();
        world.linked_routes[0].target = LinkedRouteTargetV1::Binding {
            module: ModuleRefV1::Local { module: ArtifactModuleId(2) },
            name: "bar".into(),
            semantics: BindingSemanticsV1::Declaration,
            access: BindingAccessV1::Get,
        };

        assert!(world.validate(&ValidationLimits::default()).is_err());
    }
}
