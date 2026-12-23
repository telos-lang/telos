//! Static `CLI_SCHEMA` projection from validated [`crate::cli_derive_plan::CliDerivationPlan`]s (C8).
//!
//! Consumes `snapshot.cli_derivation_plans` directly — never duplicates
//! derivation resolution, attribute parsing, or casing helpers, and never
//! projects invalid targets into `.telosc` artifacts.

use crate::cli_derive_plan::{CliAliasPlan, CliDeprecationPlan, CliValueHintPlan};
use crate::cli_derive_plan::{CliCommandPlan, CliCommandShapePlan, CliDerivationPlan, CliFieldPlan, CliFieldRole, CliSubcommandKind, to_upper_kebab_case};
use telos_compiler_artifact::cli_schema::{CliAliasV2, CliDeprecationV2, CliSourceRefV2, CliValueHintV2};
fn deprecation(d: &CliDeprecationPlan) -> CliDeprecationV2 {
    CliDeprecationV2 {
        message: d.message.clone(),
        replacement: d.replacement.clone(),
    }
}
fn alias(a: &CliAliasPlan) -> CliAliasV2 {
    CliAliasV2 {
        spelling: a.spelling.clone(),
        hidden: a.hidden,
        deprecation: a.deprecation.as_ref().map(deprecation),
    }
}
fn hint(h: CliValueHintPlan) -> CliValueHintV2 {
    match h {
        CliValueHintPlan::None => CliValueHintV2::None,
        CliValueHintPlan::File => CliValueHintV2::File,
        CliValueHintPlan::Dir => CliValueHintV2::Dir,
        CliValueHintPlan::Path => CliValueHintV2::Path,
        CliValueHintPlan::Command => CliValueHintV2::Command,
    }
}
use crate::identity::{DeclarationId, ModuleId};
use crate::snapshot::SemanticSnapshot;
use std::collections::BTreeMap;
use telos_compiler_artifact::cli_schema::{
    CliBindingId, CliCommandId, CliCommandNodeV2, CliOptionKindV1, CliOptionSpecV2, CliPositionalSpecV2, CliSchemaSectionV2, CliTargetSchemaV2,
};

/// Collects all validated `deriving CliArguments` plans in owned modules and
/// projects them into a deterministic `CliSchemaSectionV2`.
///
/// Invalid targets are skipped so `CLI_SCHEMA` never advertises a broken target.
/// Returns `None` when no owned module has a valid derived `CliArguments` target.
pub fn collect_cli_schema_section(snapshot: &SemanticSnapshot, owned: impl Fn(&ModuleId) -> bool) -> Option<CliSchemaSectionV2> {
    let mut targets = Vec::new();
    for plan in snapshot.cli_derivation_plans.values() {
        if !plan.valid || !owned(&plan.module) {
            continue;
        }
        targets.push(project_plan_v2(plan, snapshot.cli_derivation_plans.as_ref()));
    }
    if targets.is_empty() {
        return None;
    }
    targets.sort_by(|a, b| a.target_name.cmp(&b.target_name));
    Some(CliSchemaSectionV2 { targets })
}

/// Projects one validated [`CliDerivationPlan`] into a `CliTargetSchemaV2`,
/// expanding `@flatten` fragments and delegated subcommand trees recursively.
pub fn project_plan_v2(plan: &CliDerivationPlan, all_plans: &BTreeMap<DeclarationId, CliDerivationPlan>) -> CliTargetSchemaV2 {
    let target_name = if plan.root.source_ref.module.is_empty() {
        plan.type_name.clone()
    } else {
        format!("{}::{}", plan.root.source_ref.module, plan.type_name)
    };
    let mut commands = Vec::new();
    let root_id = project_command_node_v2(&plan.root, None, all_plans, &mut commands, 0);
    CliTargetSchemaV2 {
        target_name,
        root_command: root_id,
        commands,
    }
}

fn project_command_node_v2(
    cmd: &CliCommandPlan,
    parent: Option<CliCommandId>,
    all_plans: &BTreeMap<DeclarationId, CliDerivationPlan>,
    out: &mut Vec<CliCommandNodeV2>,
    depth: usize,
) -> CliCommandId {
    let id = CliCommandId(out.len() as u32);
    let aliases = cmd.aliases.iter().map(alias).collect();
    match &cmd.shape {
        CliCommandShapePlan::Leaf { fields, .. } => {
            let mut options = Vec::new();
            let mut positionals = Vec::new();
            let mut next_binding = 0u32;
            collect_leaf_fields_v2(fields, all_plans, &mut options, &mut positionals, &mut next_binding, 0);
            out.push(CliCommandNodeV2 {
                long_description: cmd.long_description.clone(),
                examples: cmd.examples.clone(),
                hidden: cmd.hidden.clone(),
                deprecation: cmd.deprecation.as_ref().map(deprecation),
                source_ref: Some(CliSourceRefV2 {
                    module: cmd.source_ref.module.clone(),
                    declaration: cmd.source_ref.declaration.clone(),
                    member: cmd.source_ref.member.clone(),
                }),
                id,
                parent,
                name: cmd.name.clone(),
                summary: cmd.summary.clone(),
                version: cmd.version.clone(),
                aliases,
                options,
                positionals,
                constraints: Vec::new(),
            });
        }
        CliCommandShapePlan::Group { subcommands } => {
            out.push(CliCommandNodeV2 {
                long_description: cmd.long_description.clone(),
                examples: cmd.examples.clone(),
                hidden: cmd.hidden.clone(),
                deprecation: cmd.deprecation.as_ref().map(deprecation),
                source_ref: Some(CliSourceRefV2 {
                    module: cmd.source_ref.module.clone(),
                    declaration: cmd.source_ref.declaration.clone(),
                    member: cmd.source_ref.member.clone(),
                }),
                id,
                parent,
                name: cmd.name.clone(),
                summary: cmd.summary.clone(),
                version: cmd.version.clone(),
                aliases,
                options: Vec::new(),
                positionals: Vec::new(),
                constraints: Vec::new(),
            });
            if depth < 16 {
                for sub in subcommands {
                    match &sub.kind {
                        CliSubcommandKind::Inline(inner) => {
                            project_command_node_v2(inner, Some(id), all_plans, out, depth + 1);
                        }
                        CliSubcommandKind::Delegated { target_decl, .. } => {
                            if let Some(target_plan) = all_plans.get(target_decl) {
                                let mut grafted = target_plan.root.clone();
                                grafted.name = sub.name.clone();
                                if sub.version.is_some() {
                                    grafted.version = sub.version.clone();
                                }
                                if sub.long_description.is_some() {
                                    grafted.long_description = sub.long_description.clone();
                                }
                                if !sub.examples.is_empty() {
                                    grafted.examples = sub.examples.clone();
                                }
                                if sub.summary.is_some() {
                                    grafted.summary = sub.summary.clone();
                                }
                                if !sub.aliases.is_empty() {
                                    grafted.aliases = sub.aliases.clone();
                                }
                                if sub.hidden {
                                    grafted.hidden = true;
                                }
                                if sub.deprecation.is_some() {
                                    grafted.deprecation = sub.deprecation.clone();
                                }
                                project_command_node_v2(&grafted, Some(id), all_plans, out, depth + 1);
                            } else {
                                out.push(CliCommandNodeV2 {
                                    long_description: sub.long_description.clone(),
                                    examples: sub.examples.clone(),
                                    hidden: sub.hidden.clone(),
                                    deprecation: sub.deprecation.as_ref().map(deprecation),
                                    source_ref: None,
                                    id: CliCommandId(out.len() as u32),
                                    parent: Some(id),
                                    name: sub.name.clone(),
                                    summary: sub.summary.clone(),
                                    version: sub.version.clone(),
                                    aliases: sub.aliases.iter().map(alias).collect(),
                                    options: Vec::new(),
                                    positionals: Vec::new(),
                                    constraints: Vec::new(),
                                });
                            }
                        }
                    }
                }
            }
        }
    }
    id
}

fn collect_leaf_fields_v2(
    fields: &[CliFieldPlan],
    all_plans: &BTreeMap<DeclarationId, CliDerivationPlan>,
    options: &mut Vec<CliOptionSpecV2>,
    positionals: &mut Vec<CliPositionalSpecV2>,
    next_binding: &mut u32,
    depth: usize,
) {
    if depth > 16 {
        return;
    }
    for f in fields {
        match &f.role {
            CliFieldRole::Flatten { target_decl, .. } => {
                if let Some(decl) = target_decl
                    && let Some(plan) = all_plans.get(decl)
                    && let CliCommandShapePlan::Leaf { fields: child_fields, .. } = &plan.root.shape
                {
                    collect_leaf_fields_v2(child_fields, all_plans, options, positionals, next_binding, depth + 1);
                }
            }
            CliFieldRole::Argument | CliFieldRole::Rest => {
                let binding = CliBindingId(*next_binding);
                *next_binding += 1;
                let is_rest = matches!(f.role, CliFieldRole::Rest);
                positionals.push(CliPositionalSpecV2 {
                    default_display: f.default_expr.as_ref().map(|d| d.display.clone()),
                    possible_values: f.possible_values.clone(),
                    value_hint: hint(f.value_hint),
                    deprecation: f.deprecation.as_ref().map(deprecation),
                    binding,
                    canonical_name: f.local_name.clone(),
                    value_name: f.value_name.clone().unwrap_or_else(|| to_upper_kebab_case(&f.local_name)),
                    value_type: f.value_type.display_name(),
                    required: !is_rest && !f.value_type.is_option() && f.default_expr.is_none(),
                    rest: is_rest,
                    hidden: f.hidden,
                    help: f.help.clone(),
                });
            }
            CliFieldRole::Flag | CliFieldRole::CountFlag | CliFieldRole::Option => {
                let binding = CliBindingId(*next_binding);
                *next_binding += 1;
                let kind = match f.role {
                    CliFieldRole::Flag => CliOptionKindV1::Flag,
                    CliFieldRole::CountFlag => CliOptionKindV1::CountFlag,
                    CliFieldRole::Option if f.value_type.is_list() => CliOptionKindV1::Repeated,
                    _ => CliOptionKindV1::Single,
                };
                let required = match kind {
                    CliOptionKindV1::Flag | CliOptionKindV1::CountFlag => false,
                    CliOptionKindV1::Repeated => f.required_attr,
                    CliOptionKindV1::Single => !f.value_type.is_option() && f.default_expr.is_none(),
                };
                options.push(CliOptionSpecV2 {
                    section: f.section.clone(),
                    env_delimiter: f.env_delimiter.clone(),
                    possible_values: f.possible_values.clone(),
                    value_hint: hint(f.value_hint),
                    deprecation: f.deprecation.as_ref().map(deprecation),
                    global: f.global.clone(),
                    binding,
                    canonical_name: f.local_name.clone(),
                    kind,
                    long: f.long.clone(),
                    short: f.short,
                    value_name: f.value_name.clone(),
                    value_type: f.value_type.display_name(),
                    required,
                    hidden: f.hidden,
                    default_display: f.default_expr.as_ref().map(|d| d.display.clone()),
                    env_var: f.env_var.clone(),
                    help: f.help.clone(),
                    aliases: f.aliases.iter().map(alias).collect(),
                });
            }
        }
    }
}
