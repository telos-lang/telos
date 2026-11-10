//! Module-world schema 7 carries canonical selector routes and patterns.
//!
//! Schema 7 wraps schema 5 and replaces name-based exports with single-authority
//! selector routes.

use crate::codec::{BinaryReader, BinaryWriter};
use crate::module_world::{ArtifactModuleId, BindingSemanticsV1, Decode, SpanV1, Wire, invalid, record, tagged};
use crate::module_world_v5::{ModuleRefV1, ModuleWorldV5};
use crate::module_world_v6::{MODULE_WORLD_SCHEMA_V6, ModuleWorldV6};
use crate::{ArtifactError, ValidationError, ValidationLimits};
use telos_common::selector::{Selector, SelectorPattern};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};

/// Section schema number of [`ModuleWorldV7`].
pub const MODULE_WORLD_SCHEMA_V7: u32 = 7;

tagged!(BindingAccessV1 {
    0 => Get,
    1 => Set,
});

tagged!(RouteTargetV1 {
    0 => LocalBinding { name: String, semantics: BindingSemanticsV1, access: BindingAccessV1 },
    1 => LocalFunction { selector: String },
    2 => ImportedLocal { local: String, local_selector: String },
    3 => ReExport { import_path: String, remote: String },
    4 => CanonicalBinding { module: ModuleRefV1, name: String, semantics: BindingSemanticsV1, access: BindingAccessV1 },
    5 => Module { import_path: String },
});

record!(ModuleRouteV1 {
    module: ArtifactModuleId,
    public_selector: String,
    target: RouteTargetV1,
    span: SpanV1,
});

record!(RoutePatternV1 {
    module: ArtifactModuleId,
    import_path: String,
    remote: String,
    public_base: Option<String>,
    span: SpanV1,
});

/// Module world with canonical selector routes and unexpanded route patterns.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleWorldV7 {
    /// Existing portable module world.
    pub module_world: ModuleWorldV5,
    /// Canonical routes, strictly sorted by `(module, Selector)`.
    pub routes: Vec<ModuleRouteV1>,
    /// Unexpanded route patterns.
    pub route_patterns: Vec<RoutePatternV1>,
}

impl Wire for ModuleWorldV7 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.module_world.write(out)?;
        self.routes.write(out)?;
        self.route_patterns.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                module_world: ModuleWorldV5::read(input)?,
                routes: Vec::<ModuleRouteV1>::read(input)?,
                route_patterns: Vec::<RoutePatternV1>::read(input)?,
            })
        })
    }
}

impl ModuleWorldV7 {
    /// Serializes schema 7.
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut out = BinaryWriter::new();
        out.write_u32(MODULE_WORLD_SCHEMA_V7);
        self.write(&mut out)?;
        Ok(out.into_vec())
    }

    /// Decodes and validates schema 7 under a cumulative allocation budget.
    pub fn decode_with_allocation_budget(
        bytes: &[u8],
        limits: &ValidationLimits,
        transaction: &mut AllocationBudget,
    ) -> Result<Self, ArtifactError> {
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
            if schema != MODULE_WORLD_SCHEMA_V7 {
                return Err(ValidationError::IncompatibleAbi {
                    kind: "module_world_schema",
                    found: schema,
                    expected: MODULE_WORLD_SCHEMA_V7,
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

    /// Decodes schema 7 with a default section allocation budget.
    pub fn decode(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let mut budget = AllocationBudget::new(usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?);
        Self::decode_with_allocation_budget(bytes, limits, &mut budget)
    }

    /// Decodes schemas 2 through 7, lifting older worlds into schema 7.
    pub fn decode_any_with_allocation_budget(
        bytes: &[u8],
        limits: &ValidationLimits,
        transaction: &mut AllocationBudget,
    ) -> Result<Self, ArtifactError> {
        let schema = BinaryReader::new(bytes).read_u32()?;
        if schema == MODULE_WORLD_SCHEMA_V7 {
            return Self::decode_with_allocation_budget(bytes, limits, transaction);
        }
        let v6 = ModuleWorldV6::decode_any_with_allocation_budget(bytes, limits, transaction)?;
        Self::lift_v6(v6)
    }

    /// Lifts schema 6 (and transitively schemas <= 5) into schema 7.
    pub fn lift_v6(v6: ModuleWorldV6) -> Result<Self, ArtifactError> {
        use crate::module_world_v5::UnlinkedTargetV2;

        let mut routes = Vec::new();
        for (m_idx, module) in v6.module_world.modules.iter().enumerate() {
            let module_id = ArtifactModuleId(m_idx as u32);
            for export in &module.exports {
                let getter = Selector::getter(&export.exported_name)
                    .map_err(|_| invalid("old export name cannot form a canonical getter selector"))?;
                let target = match &export.target {
                    UnlinkedTargetV2::Local { name } => {
                        if let Some(decl) = module.declarations.iter().find(|d| &d.name == name) {
                            RouteTargetV1::LocalBinding {
                                name: name.clone(),
                                semantics: decl.semantics.clone(),
                                access: BindingAccessV1::Get,
                            }
                        } else {
                            let local_getter = Selector::getter(name)
                                .map_err(|_| invalid("old imported local export name cannot form a getter selector"))?;
                            RouteTargetV1::ImportedLocal {
                                local: name.clone(),
                                local_selector: local_getter.encode(),
                            }
                        }
                    }
                    UnlinkedTargetV2::ReExport { path, remote } => {
                        let remote_getter = Selector::getter(remote)
                            .map_err(|_| invalid("old re-export remote name cannot form a getter selector"))?;
                        RouteTargetV1::ReExport {
                            import_path: format_import_path(path),
                            remote: remote_getter.encode(),
                        }
                    }
                    UnlinkedTargetV2::CanonicalDeclaration { module: target_mod, name } => {
                        RouteTargetV1::CanonicalBinding {
                            module: *target_mod,
                            name: name.clone(),
                            semantics: BindingSemanticsV1::Declaration,
                            access: BindingAccessV1::Get,
                        }
                    }
                };
                routes.push(ModuleRouteV1 {
                    module: module_id,
                    public_selector: getter.encode(),
                    target,
                    span: export.span.clone(),
                });
            }
        }

        for func in v6.function_exports {
            let fn_sel = Selector::try_decode_exact(&func.selector)
                .map_err(|_| invalid("invalid function export selector in v6 lift"))?;
            routes.push(ModuleRouteV1 {
                module: func.module,
                public_selector: fn_sel.encode(),
                target: RouteTargetV1::LocalFunction {
                    selector: fn_sel.encode(),
                },
                span: func.span,
            });
        }

        // Sort routes strictly by (module, Selector order)
        routes.sort_by(|a, b| {
            let sel_a = Selector::try_decode_exact(&a.public_selector).unwrap();
            let sel_b = Selector::try_decode_exact(&b.public_selector).unwrap();
            (a.module.0, sel_a).cmp(&(b.module.0, sel_b))
        });

        // Deduplicate check
        for pair in routes.windows(2) {
            let sel0 = Selector::try_decode_exact(&pair[0].public_selector).unwrap();
            let sel1 = Selector::try_decode_exact(&pair[1].public_selector).unwrap();
            if (pair[0].module.0, sel0) == (pair[1].module.0, sel1) {
                return Err(invalid("duplicate route encountered while lifting v6 to v7"));
            }
        }

        let world = Self {
            module_world: v6.module_world,
            routes,
            route_patterns: Vec::new(),
        };
        Ok(world)
    }

    /// Validates the base world and canonical route tables.
    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        self.module_world.validate(limits)?;
        if self.routes.len() + self.route_patterns.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("routes table exceeds its item budget"));
        }

        let mut previous_route: Option<(u32, Selector)> = None;
        for route in &self.routes {
            self.module_world
                .modules
                .get(route.module.0 as usize)
                .ok_or_else(|| invalid("route references an absent local module"))?;
            if route.public_selector.is_empty() || route.span.start > route.span.end {
                return Err(invalid("route has an empty selector or reversed source span"));
            }
            let public_selector = Selector::try_decode_exact(&route.public_selector)
                .map_err(|_| invalid("route public selector is not canonical exact syntax"))?;
            if public_selector.encode() != route.public_selector {
                return Err(invalid("route public selector is not canonical spelling"));
            }
            let key = (route.module.0, public_selector.clone());
            if let Some((prev_mod, ref prev_sel)) = previous_route {
                if (prev_mod, prev_sel) >= (key.0, &key.1) {
                    return Err(invalid("routes are not strictly sorted by (module, Selector)"));
                }
            }
            previous_route = Some(key);

            match &route.target {
                RouteTargetV1::LocalBinding { name, semantics, access } => {
                    if name.is_empty() {
                        return Err(invalid("local binding route has empty name"));
                    }
                    if *access == BindingAccessV1::Set && !matches!(semantics, BindingSemanticsV1::Runtime { mutable: true }) {
                        return Err(invalid("Setter route requires mutable runtime semantics"));
                    }
                }
                RouteTargetV1::LocalFunction { selector } => {
                    if selector.is_empty() {
                        return Err(invalid("local function route has empty selector"));
                    }
                    let fn_sel = Selector::try_decode_exact(selector)
                        .map_err(|_| invalid("local function target selector is not canonical exact syntax"))?;
                    if fn_sel.encode() != *selector {
                        return Err(invalid("local function target selector is not canonical spelling"));
                    }
                }
                RouteTargetV1::ImportedLocal { local, local_selector } => {
                    if local.is_empty() || local_selector.is_empty() {
                        return Err(invalid("imported local route has empty local name or selector"));
                    }
                    let sel = Selector::try_decode_exact(local_selector)
                        .map_err(|_| invalid("imported local selector is not canonical exact syntax"))?;
                    if sel.encode() != *local_selector {
                        return Err(invalid("imported local selector is not canonical spelling"));
                    }
                }
                RouteTargetV1::ReExport { import_path, remote } => {
                    if import_path.is_empty() || remote.is_empty() {
                        return Err(invalid("re-export route has empty import path or remote selector"));
                    }
                    let sel = Selector::try_decode_exact(remote)
                        .map_err(|_| invalid("re-export remote selector is not canonical exact syntax"))?;
                    if sel.encode() != *remote {
                        return Err(invalid("re-export remote selector is not canonical spelling"));
                    }
                }
                RouteTargetV1::CanonicalBinding { name, semantics, access, .. } => {
                    if name.is_empty() {
                        return Err(invalid("canonical binding route has empty name"));
                    }
                    if *access == BindingAccessV1::Set && !matches!(semantics, BindingSemanticsV1::Runtime { mutable: true }) {
                        return Err(invalid("Setter route requires mutable runtime semantics"));
                    }
                }
                RouteTargetV1::Module { import_path } => {
                    if import_path.is_empty() {
                        return Err(invalid("module route has empty import path"));
                    }
                }
            }
        }

        for pattern in &self.route_patterns {
            self.module_world
                .modules
                .get(pattern.module.0 as usize)
                .ok_or_else(|| invalid("route pattern references an absent local module"))?;
            if pattern.import_path.is_empty() || pattern.remote.is_empty() || pattern.span.start > pattern.span.end {
                return Err(invalid("route pattern has empty path/remote or reversed span"));
            }
            let pat = SelectorPattern::try_decode_pattern(&pattern.remote)
                .map_err(|_| invalid("route pattern remote is not valid pattern syntax"))?;
            if pat.encode() != pattern.remote {
                return Err(invalid("route pattern remote is not canonical spelling"));
            }
            if let Some(ref base) = pattern.public_base {
                if base.is_empty() {
                    return Err(invalid("route pattern has empty public base alias"));
                }
            }
        }

        Ok(())
    }
}

fn format_import_path(path: &crate::module_world::ImportPathV1) -> String {
    use crate::module_world::ImportRootV1;
    let mut s = String::new();
    match &path.root {
        ImportRootV1::Absolute { segment } => {
            s.push_str(&segment.name);
        }
        ImportRootV1::Relative { dots, .. } => {
            for _ in 0..*dots {
                s.push('.');
            }
        }
    }
    for seg in &path.segments {
        if !s.is_empty() && !s.ends_with('.') {
            s.push('/');
        }
        s.push_str(&seg.name);
    }
    s
}

/// Returns the schema number used by the immediately preceding module world.
pub const fn preceding_schema() -> u32 {
    MODULE_WORLD_SCHEMA_V6
}
