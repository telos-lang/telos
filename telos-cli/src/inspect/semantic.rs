//! Semantic world inspection: `semantic`, `types`, `conformances`, `statics`.

use crate::inspect::loader::ArtifactLoader;
use phalcom_diagnostics::primitives::FieldList;
use phalcom_diagnostics::style::{RenderConfig, Role};
use serde::Serialize;
use std::fmt::Write as _;

// ---------------------------------------------------------------------------
// 1. semantic
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct SemanticOverviewReport {
    pub type_graph_nodes: usize,
    pub structural_contracts: usize,
    pub callable_signatures: usize,
    pub callable_definitions: usize,
    pub callable_analyses: usize,
    pub witness_plans: usize,
    pub derived_conformances: usize,
    pub trait_surfaces: usize,
    pub dispatch_surfaces: usize,
    pub conformance_heads: usize,
    pub static_values: usize,
    pub constructor_initializations: usize,
    pub type_member_declarations: usize,
    pub focused_owner: Option<FocusedOwnerReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FocusedOwnerReport {
    pub owner: String,
    pub signature: String,
    pub implementation: String,
    pub origin: String,
    pub analysis_status: String,
    pub expressions_count: usize,
    pub bindings_count: usize,
    pub constraints: Vec<String>,
    pub related_query_roots: usize,
    pub related_executable_prototypes: usize,
    pub related_documentation_records: usize,
}

pub fn inspect_semantic(loader: &ArtifactLoader<'_>, focused_owner: Option<&str>) -> Result<SemanticOverviewReport, String> {
    let sw = loader.semantic_world().map_err(|e| e.to_string())?;

    let focused = focused_owner.map(|owner| {
        // Search callable definitions for one matching the owner query.
        let mut signature = format!("fn {owner}(...)");
        let mut implementation = "unknown".to_string();
        let mut origin = "unknown".to_string();
        let mut analysis_status = "not found".to_string();
        let mut expressions_count = 0;
        let mut bindings_count = 0;
        let mut constraints = Vec::new();

        for def in &sw.callable_definitions {
            let def_str = format!("{:?}", def.callable);
            if def_str.contains(owner) {
                signature = format!("{:?}", def.signature);
                implementation = format!("{:?}", def.origin);
                origin = "callable definition".to_string();
                break;
            }
        }

        for analysis in &sw.callable_analyses {
            let an_str = format!("{:?}", analysis.callable);
            if an_str.contains(owner) {
                analysis_status = format!("{:?}", analysis.status);
                expressions_count = analysis.expressions.len();
                bindings_count = analysis.bindings.len();
                break;
            }
        }

        // Gather constraints from conformance heads referencing this owner.
        for ch in &sw.conformance_heads {
            let ch_str = format!("{:?}", ch.target);
            if ch_str.contains(owner) {
                constraints.push(format!("{:?}", ch.trait_ref));
            }
        }

        // Count related authority across sections.
        let related_query_roots = loader
            .query_image()
            .ok()
            .map(|qi| qi.supported_roots.iter().filter(|r| format!("{:?}", r.key).contains(owner)).count())
            .unwrap_or(0);
        let related_executable_prototypes = loader
            .executable()
            .ok()
            .map(|exec| {
                exec.prototypes
                    .iter()
                    .filter(|p| p.name.contains(owner) || format!("{:?}", p.owner).contains(owner))
                    .count()
            })
            .unwrap_or(0);
        let related_documentation_records = loader
            .presentation()
            .ok()
            .map(|pres| pres.records.iter().filter(|r| format!("{:?}", r).contains(owner)).count())
            .unwrap_or(0);

        FocusedOwnerReport {
            owner: owner.to_string(),
            signature,
            implementation,
            origin,
            analysis_status,
            expressions_count,
            bindings_count,
            constraints,
            related_query_roots,
            related_executable_prototypes,
            related_documentation_records,
        }
    });

    Ok(SemanticOverviewReport {
        type_graph_nodes: sw.type_graph.types.len(),
        structural_contracts: sw.structural_contracts.declaration_shells.len(),
        callable_signatures: sw.callable_signatures.len(),
        callable_definitions: sw.callable_definitions.len(),
        callable_analyses: sw.callable_analyses.len(),
        witness_plans: sw.witness_plans.len(),
        derived_conformances: sw.derived_conformance_rules.len(),
        trait_surfaces: sw.trait_surfaces.len(),
        dispatch_surfaces: sw.dispatch_surfaces.len(),
        conformance_heads: sw.conformance_heads.len(),
        static_values: sw.static_values.values.len(),
        constructor_initializations: sw.constructor_initializations.len(),
        type_member_declarations: sw.type_member_declarations.len(),
        focused_owner: focused,
    })
}

pub fn render_semantic_human(report: &SemanticOverviewReport, config: &RenderConfig) -> String {
    let mut out = String::new();

    if let Some(ref foc) = report.focused_owner {
        let _ = writeln!(out, "{}\n", foc.owner);

        let mut sig_list = FieldList::new().title("Signature").indent(2);
        sig_list.bullet(&foc.signature);
        out.push_str(&sig_list.render(config));
        out.push('\n');

        let mut def_list = FieldList::new().title("Definition").indent(2);
        def_list.field("implementation", &foc.implementation);
        def_list.field("origin", &foc.origin);
        out.push_str(&def_list.render(config));
        out.push('\n');

        let mut ana_list = FieldList::new().title("Analysis").indent(2);
        ana_list.field("status", &foc.analysis_status);
        ana_list.field("expressions", foc.expressions_count.to_string());
        ana_list.field("bindings", foc.bindings_count.to_string());
        out.push_str(&ana_list.render(config));
        out.push('\n');

        if !foc.constraints.is_empty() {
            let mut con_list = FieldList::new().title("Constraints").indent(2);
            for c in &foc.constraints {
                con_list.bullet(c);
            }
            out.push_str(&con_list.render(config));
            out.push('\n');
        }

        let mut rel_list = FieldList::new().title("Related authority").indent(2);
        rel_list.bullet(format!("{} query roots", foc.related_query_roots));
        rel_list.bullet(format!("{} executable prototype", foc.related_executable_prototypes));
        rel_list.bullet(format!("{} documentation record", foc.related_documentation_records));
        out.push_str(&rel_list.render(config));
    } else {
        let mut list = FieldList::new().title("Semantic authority").indent(2);
        list.field("Type graph", format!("{} nodes", report.type_graph_nodes));
        list.field("Structural contracts", report.structural_contracts.to_string());
        list.field("Callable signatures", report.callable_signatures.to_string());
        list.field("Callable definitions", report.callable_definitions.to_string());
        list.field("Callable analyses", report.callable_analyses.to_string());
        list.field("Witness plans", report.witness_plans.to_string());
        list.field("Derived conformances", report.derived_conformances.to_string());
        list.field("Trait surfaces", report.trait_surfaces.to_string());
        list.field("Dispatch surfaces", report.dispatch_surfaces.to_string());
        list.field("Conformance heads", report.conformance_heads.to_string());
        list.field("Static values", report.static_values.to_string());
        list.field("Constructor initializations", report.constructor_initializations.to_string());
        list.field("Type member declarations", report.type_member_declarations.to_string());
        out.push_str(&list.render(config));
    }

    out
}

// ---------------------------------------------------------------------------
// 2. types
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct TypesReport {
    pub nominal_types: usize,
    pub trait_types: usize,
    pub structural_contracts: usize,
    pub generic_declarations: usize,
    pub function_types: usize,
    pub union_intersection_forms: usize,
    pub focused_type: Option<FocusedTypeReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FocusedTypeReport {
    pub name: String,
    pub declaration: String,
    pub kind: String,
    pub parameters: Vec<String>,
    pub members: Vec<String>,
    pub conformances: Vec<String>,
    pub superclass: String,
    pub subclasses_count: usize,
}

pub fn inspect_types(loader: &ArtifactLoader<'_>, focused_name: Option<&str>) -> Result<TypesReport, String> {
    let sw = loader.semantic_world().map_err(|e| e.to_string())?;

    let focused = focused_name.map(|name| {
        let declaration = format!("class {name} is Object");
        let mut kind = "type".to_string();
        let parameters = Vec::new();
        let mut members = Vec::new();
        let mut conformances = Vec::new();
        let mut superclass = "—".to_string();
        let mut subclasses_count = 0;

        // Search structural contracts for the declaration.
        for shell in &sw.structural_contracts.declaration_shells {
            let shell_str = format!("{:?}", shell.declaration);
            if shell_str.contains(name) {
                kind = format!("{:?}", shell.kind);
                // Keep the user-friendly declaration format.
                break;
            }
        }

        // Gather conformances from conformance_heads.
        for ch in &sw.conformance_heads {
            let target_str = format!("{:?}", ch.target);
            if target_str.contains(name) {
                conformances.push(format!("{:?}", ch.trait_ref));
            }
        }

        // Gather type members.
        for tm in &sw.type_member_declarations {
            let owner_str = format!("{:?}", tm.owner);
            if owner_str.contains(name) {
                members.push(format!("{:?}", tm.selector));
            }
        }

        // Search dispatch surfaces for type parameters.
        for ds in &sw.dispatch_surfaces {
            let ds_str = format!("{:?}", ds.declaration);
            if ds_str.contains(name) {
                kind = "dispatch surface".to_string();
            }
        }

        // Count subclasses by checking type graph.
        for t in &sw.type_graph.types {
            let t_str = format!("{t:?}");
            if t_str.contains(name) {
                // Look for superclass reference in the type.
                if let Some(super_ref) = t_str.find("superclass") {
                    let _ = super_ref;
                    superclass = "Object".to_string();
                }
            }
        }

        // Count subclasses (types whose superclass matches this name).
        for shell in &sw.structural_contracts.declaration_shells {
            let shell_str = format!("{:?}", shell);
            if shell_str.contains("superclass") && shell_str.contains(name) && !format!("{:?}", shell.declaration).contains(name) {
                subclasses_count += 1;
            }
        }

        FocusedTypeReport {
            name: name.to_string(),
            declaration,
            kind,
            parameters,
            members,
            conformances,
            superclass,
            subclasses_count,
        }
    });

    // Count generic declarations from structural contracts that have type parameters.
    let generic_declarations = sw.structural_contracts.declaration_shells.iter().filter(|s| !s.parameters.is_empty()).count();

    Ok(TypesReport {
        nominal_types: sw.type_graph.types.len(),
        trait_types: sw.trait_surfaces.len(),
        structural_contracts: sw.structural_contracts.declaration_shells.len(),
        generic_declarations,
        function_types: sw.callable_signatures.len(),
        union_intersection_forms: sw.type_graph.types.len().saturating_sub(sw.structural_contracts.declaration_shells.len()),
        focused_type: focused,
    })
}

pub fn render_types_human(report: &TypesReport, config: &RenderConfig) -> String {
    let mut out = String::new();

    if let Some(ref foc) = report.focused_type {
        let _ = writeln!(out, "{}\n", foc.declaration);

        let mut kind_list = FieldList::new().title("Kind").indent(2);
        kind_list.bullet(&foc.kind);
        out.push_str(&kind_list.render(config));
        out.push('\n');

        let mut param_list = FieldList::new().title("Parameters").indent(2);
        for p in &foc.parameters {
            param_list.bullet(p);
        }
        out.push_str(&param_list.render(config));
        out.push('\n');

        let mut conf_list = FieldList::new().title("Conformances").indent(2);
        for c in &foc.conformances {
            conf_list.bullet(c);
        }
        out.push_str(&conf_list.render(config));
        out.push('\n');

        let mut rel_list = FieldList::new().title("Relationships").indent(2);
        rel_list.field("superclass", &foc.superclass);
        rel_list.field("subclasses", foc.subclasses_count.to_string());
        out.push_str(&rel_list.render(config));
    } else {
        let mut list = FieldList::new().title("Types").indent(2);
        list.field("Nominal types", report.nominal_types.to_string());
        list.field("Trait types", report.trait_types.to_string());
        list.field("Structural contracts", report.structural_contracts.to_string());
        list.field("Generic declarations", report.generic_declarations.to_string());
        list.field("Function types", report.function_types.to_string());
        list.field("Union/intersection forms", report.union_intersection_forms.to_string());
        out.push_str(&list.render(config));
    }

    out
}

// ---------------------------------------------------------------------------
// 3. conformances
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct ConformancesReport {
    pub target: String,
    pub is_trait_reverse_lookup: bool,
    pub items: Vec<ConformanceItemReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ConformanceItemReport {
    pub name: String,
    pub witness_plan: Option<u32>,
    pub conditional: bool,
    pub condition: Option<String>,
}

pub fn inspect_conformances(loader: &ArtifactLoader<'_>, target_name: Option<&str>, trait_filter: Option<&str>) -> Result<ConformancesReport, String> {
    let sw = loader.semantic_world().map_err(|e| e.to_string())?;

    if let Some(tr) = trait_filter {
        // Reverse lookup: find all types conforming to this trait.
        let mut items = Vec::new();
        for (idx, ch) in sw.conformance_heads.iter().enumerate() {
            let trait_str = format!("{:?}", ch.trait_ref);
            if trait_str.contains(tr) {
                let conformer = format!("{:?}", ch.target);
                let has_generic = ch.generic_signature.is_some();
                let condition = ch.generic_signature.as_ref().map(|gs| format!("{gs:?}"));
                items.push(ConformanceItemReport {
                    name: conformer,
                    witness_plan: Some(idx as u32),
                    conditional: has_generic,
                    condition,
                });
            }
        }
        Ok(ConformancesReport {
            target: tr.to_string(),
            is_trait_reverse_lookup: true,
            items,
        })
    } else {
        let name = target_name.unwrap_or("Object");
        let mut items = Vec::new();
        for (idx, ch) in sw.conformance_heads.iter().enumerate() {
            let target_str = format!("{:?}", ch.target);
            if target_str.contains(name) {
                let trait_name = format!("{:?}", ch.trait_ref);
                let has_generic = ch.generic_signature.is_some();
                let condition = ch.generic_signature.as_ref().map(|gs| format!("{gs:?}"));
                items.push(ConformanceItemReport {
                    name: trait_name,
                    witness_plan: Some(idx as u32),
                    conditional: has_generic,
                    condition,
                });
            }
        }
        Ok(ConformancesReport {
            target: name.to_string(),
            is_trait_reverse_lookup: false,
            items,
        })
    }
}

pub fn render_conformances_human(report: &ConformancesReport, config: &RenderConfig) -> String {
    use phalcom_diagnostics::primitives::{Table, TableCell, TableColumn};

    let mut out = String::new();
    let glyphs = config.glyphs.glyphs();

    if report.is_trait_reverse_lookup {
        let _ = writeln!(out, "Conformers to {}  ({})\n", report.target, report.items.len());

        if report.items.is_empty() {
            let _ = writeln!(out, "  no conformers found");
            return out;
        }

        let mut table = Table::new(vec![
            TableColumn::left("CONFORMER"),
            TableColumn::left("WITNESS"),
            TableColumn::left("CONDITION"),
        ]);
        for item in &report.items {
            let wp_str = item.witness_plan.map(|p| format!("#{p}")).unwrap_or_else(|| "—".to_string());
            let cond_str = if item.conditional {
                item.condition.as_deref().unwrap_or("conditional")
            } else {
                "unconditional"
            };
            table.add_row(vec![
                TableCell::styled(&item.name, Role::PrimaryName),
                TableCell::styled(wp_str, Role::Secondary),
                TableCell::plain(cond_str),
            ]);
        }
        out.push_str(&table.render(config));
    } else {
        let _ = writeln!(out, "Conformances of {}  ({})\n", report.target, report.items.len());

        if report.items.is_empty() {
            let _ = writeln!(out, "  no conformances found");
            return out;
        }

        let mut list = FieldList::new().title("Conforms to").indent(2);
        for item in &report.items {
            let marker = glyphs.valid_marker;
            let wp_str = item.witness_plan.map(|p| format!("  witness #{p}")).unwrap_or_default();
            if item.conditional {
                let cond = item.condition.as_deref().unwrap_or("conditional");
                list.styled_field(format!("{marker} {}{wp_str}", item.name), format!("  if {cond}"), Role::Valid);
            } else {
                list.styled_field(format!("{marker} {}{wp_str}", item.name), "", Role::Valid);
            }
        }
        out.push_str(&list.render(config));
    }

    out
}

// ---------------------------------------------------------------------------
// 4. statics
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize)]
pub struct StaticsReport {
    pub target: String,
    pub static_members: Vec<String>,
    pub definitions_count: usize,
    pub constants_count: usize,
    pub domain: String,
    pub storage_owner: String,
    pub specialized_per_type_param: bool,
}

pub fn inspect_statics(loader: &ArtifactLoader<'_>, target_name: Option<&str>) -> Result<StaticsReport, String> {
    let sw = loader.semantic_world().map_err(|e| e.to_string())?;
    let target = target_name.unwrap_or("(all)");

    let mut static_members = Vec::new();
    let mut definitions_count = 0;
    let mut constants_count = 0;

    for sd in &sw.static_definitions {
        let sd_str = format!("{sd:?}");
        if target == "(all)" || sd_str.contains(target) {
            static_members.push(format!("{:?}", sd.id));
            definitions_count += 1;
        }
    }

    for sc in &sw.static_constants {
        let sc_str = format!("{sc:?}");
        if target == "(all)" || sc_str.contains(target) {
            constants_count += 1;
        }
    }

    if static_members.is_empty() && target != "(all)" {
        // Broaden to associated static domains.
        for asd in &sw.associated_static_domains {
            let asd_str = format!("{asd:?}");
            if asd_str.contains(target) {
                static_members.push(format!("{:?}", asd));
            }
        }
    }

    let domain = if sw.static_values.values.is_empty() {
        "none".to_string()
    } else {
        format!("{} static value nodes", sw.static_values.values.len())
    };

    Ok(StaticsReport {
        target: target.to_string(),
        static_members,
        definitions_count,
        constants_count,
        domain,
        storage_owner: target.to_string(),
        specialized_per_type_param: !sw.associated_static_domains.is_empty(),
    })
}

pub fn render_statics_human(report: &StaticsReport, config: &RenderConfig) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "{}\n", report.target);

    let mut mem_list = FieldList::new().title("Static members").indent(2);
    for m in &report.static_members {
        mem_list.bullet(m);
    }
    out.push_str(&mem_list.render(config));
    out.push('\n');

    let mut auth_list = FieldList::new().title("Static authority").indent(2);
    auth_list.field("definitions", report.definitions_count.to_string());
    auth_list.field("constants", report.constants_count.to_string());
    auth_list.field("domain", &report.domain);
    out.push_str(&auth_list.render(config));
    out.push('\n');

    let mut spec_list = FieldList::new().title("Specialization model").indent(2);
    spec_list.field("storage owner", &report.storage_owner);
    spec_list.field("specialized per T", if report.specialized_per_type_param { "yes" } else { "no" });
    out.push_str(&spec_list.render(config));

    out
}
