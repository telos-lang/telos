//! Source-free `CLI_SCHEMA` inspection: `telos inspect <artifact> cli`.

use crate::inspect::loader::ArtifactLoader;
use serde::Serialize;
use std::fmt::Write as _;
use telos_compiler_artifact::cli_schema::{
    CLI_SCHEMA_SCHEMA_V1, CliAliasV2, CliCommandNodeV2, CliConstraintKindV2, CliDeprecationV2, CliOptionKindV1, CliSchemaSectionV2, CliSourceRefV2,
    CliValueHintV2,
};

#[derive(Clone, Debug, Serialize)]
pub struct CliOptionReport {
    pub section: Option<String>,
    pub env_delimiter: Option<String>,
    pub possible_values: Vec<String>,
    pub value_hint: CliValueHintV2,
    pub deprecation: Option<CliDeprecationV2>,
    pub global: bool,
    pub canonical_name: String,
    pub kind: String,
    pub long: Option<String>,
    pub short: Option<String>,
    pub value_name: Option<String>,
    pub value_type: String,
    pub required: bool,
    pub hidden: bool,
    pub default_display: Option<String>,
    pub env_var: Option<String>,
    pub help: Option<String>,
    pub aliases: Vec<CliAliasV2>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CliPositionalReport {
    pub default_display: Option<String>,
    pub possible_values: Vec<String>,
    pub value_hint: CliValueHintV2,
    pub deprecation: Option<CliDeprecationV2>,
    pub canonical_name: String,
    pub value_name: String,
    pub value_type: String,
    pub required: bool,
    pub rest: bool,
    pub hidden: bool,
    pub help: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CliCommandReport {
    pub long_description: Option<String>,
    pub examples: Vec<String>,
    pub hidden: bool,
    pub deprecation: Option<CliDeprecationV2>,
    pub source_ref: Option<CliSourceRefV2>,
    pub id: u32,
    pub parent: Option<u32>,
    pub name: String,
    pub summary: Option<String>,
    pub version: Option<String>,
    pub aliases: Vec<CliAliasV2>,
    pub options: Vec<CliOptionReport>,
    pub positionals: Vec<CliPositionalReport>,
    pub constraints: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CliTargetReport {
    pub target_name: String,
    pub root_command: u32,
    pub commands: Vec<CliCommandReport>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CliSchemaReport {
    pub present: bool,
    pub schema_version: Option<u32>,
    pub targets: Vec<CliTargetReport>,
}

fn render_aliases(aliases: &[CliAliasV2]) -> String {
    aliases
        .iter()
        .map(|a| {
            format!(
                "{}{}{}",
                a.spelling,
                if a.hidden { " (hidden)" } else { "" },
                a.deprecation.as_ref().map(|d| format!(" (deprecated {})", d.message)).unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}
fn project_command(node: &CliCommandNodeV2) -> CliCommandReport {
    CliCommandReport {
        long_description: node.long_description.clone(),
        examples: node.examples.clone(),
        hidden: node.hidden.clone(),
        deprecation: node.deprecation.clone(),
        source_ref: node.source_ref.clone(),
        id: node.id.0,
        parent: node.parent.map(|p| p.0),
        name: node.name.clone(),
        summary: node.summary.clone(),
        version: node.version.clone(),
        aliases: node.aliases.clone(),
        options: node
            .options
            .iter()
            .map(|opt| CliOptionReport {
                section: opt.section.clone(),
                env_delimiter: opt.env_delimiter.clone(),
                possible_values: opt.possible_values.clone(),
                value_hint: opt.value_hint.clone(),
                deprecation: opt.deprecation.clone(),
                global: opt.global.clone(),
                canonical_name: opt.canonical_name.clone(),
                kind: match opt.kind {
                    CliOptionKindV1::Flag => "flag",
                    CliOptionKindV1::CountFlag => "count_flag",
                    CliOptionKindV1::Single => "single",
                    CliOptionKindV1::Repeated => "repeated",
                }
                .to_string(),
                long: opt.long.clone(),
                short: opt.short.map(|b| (b as char).to_string()),
                value_name: opt.value_name.clone(),
                value_type: opt.value_type.clone(),
                required: opt.required,
                hidden: opt.hidden,
                default_display: opt.default_display.clone(),
                env_var: opt.env_var.clone(),
                help: opt.help.clone(),
                aliases: opt.aliases.clone(),
            })
            .collect(),
        positionals: node
            .positionals
            .iter()
            .map(|pos| CliPositionalReport {
                default_display: pos.default_display.clone(),
                possible_values: pos.possible_values.clone(),
                value_hint: pos.value_hint.clone(),
                deprecation: pos.deprecation.clone(),
                canonical_name: pos.canonical_name.clone(),
                value_name: pos.value_name.clone(),
                value_type: pos.value_type.clone(),
                required: pos.required,
                rest: pos.rest,
                hidden: pos.hidden,
                help: pos.help.clone(),
            })
            .collect(),
        constraints: node
            .constraints
            .iter()
            .map(|c| {
                let kind = match c.kind {
                    CliConstraintKindV2::Conflicts => "conflicts",
                    CliConstraintKindV2::Requires => "requires",

                    CliConstraintKindV2::AtLeastOne => "at_least_one",
                    CliConstraintKindV2::AtMostOne => "at_most_one",
                    CliConstraintKindV2::ExactlyOne => "exactly_one",
                    CliConstraintKindV2::AllOrNone => "all_or_none",
                };
                let ids: Vec<String> = c.bindings.iter().map(|b| b.0.to_string()).collect();
                format!("{kind}({})", ids.join(", "))
            })
            .collect(),
    }
}

pub fn inspect_cli_schema(loader: &ArtifactLoader<'_>) -> Result<CliSchemaReport, String> {
    let Some(section): Option<CliSchemaSectionV2> = loader.cli_schema()? else {
        return Ok(CliSchemaReport {
            present: false,
            schema_version: None,
            targets: Vec::new(),
        });
    };
    Ok(CliSchemaReport {
        present: true,
        schema_version: loader.cli_schema_version(),
        targets: section
            .targets
            .iter()
            .map(|target| CliTargetReport {
                target_name: target.target_name.clone(),
                root_command: target.root_command.0,
                commands: target.commands.iter().map(project_command).collect(),
            })
            .collect(),
    })
}

pub fn render_cli_schema_human(report: &CliSchemaReport) -> String {
    if !report.present {
        return "no statically published CLI schema\n".to_string();
    }
    let mut out = String::new();
    let _ = writeln!(out, "CLI Schema (v{})", report.schema_version.unwrap_or(CLI_SCHEMA_SCHEMA_V1));
    for target in &report.targets {
        let _ = writeln!(out, "\nTarget: {}", target.target_name);
        for cmd in &target.commands {
            let mut depth = 0usize;
            let mut cursor = cmd.parent;
            while let Some(pid) = cursor {
                depth += 1;
                cursor = target.commands.iter().find(|c| c.id == pid).and_then(|c| c.parent);
                if depth > 16 {
                    break;
                }
            }
            let indent = "  ".repeat(depth + 1);
            let ver = cmd.version.as_deref().map(|v| format!(" v{v}")).unwrap_or_default();
            let aliases = if cmd.aliases.is_empty() {
                String::new()
            } else {
                format!(" [aliases: {}]", render_aliases(&cmd.aliases))
            };
            let _ = writeln!(out, "{indent}Command [{}]: {}{}{}", cmd.id, cmd.name, ver, aliases);
            if let Some(summary) = &cmd.summary {
                let _ = writeln!(out, "{indent}  Summary: {summary}");
            }
            if cmd.hidden {
                let _ = writeln!(out, "{indent}  Hidden");
            }
            if let Some(d) = &cmd.long_description {
                let _ = writeln!(out, "{indent}  {d}");
            }
            for ex in &cmd.examples {
                let _ = writeln!(out, "{indent}  Example: {ex}");
            }
            if let Some(src) = &cmd.source_ref {
                let _ = writeln!(
                    out,
                    "{indent}  Source: {}::{}{}",
                    src.module,
                    src.declaration,
                    src.member.as_ref().map(|m| format!(".{m}")).unwrap_or_default()
                );
            }
            if let Some(d) = &cmd.deprecation {
                let _ = writeln!(out, "{indent}  Deprecated: {}", d.message);
            }
            for opt in &cmd.options {
                let long = opt.long.as_deref().map(|l| format!("--{l}")).unwrap_or_default();
                let short = opt.short.as_deref().map(|s| format!("-{s}, ")).unwrap_or_default();
                let req = if opt.required { "required" } else { "optional" };
                let hid = if opt.hidden { ", hidden" } else { "" };
                let mut meta = Vec::new();
                if opt.global {
                    meta.push("global".into());
                }
                if let Some(s) = &opt.section {
                    meta.push(format!("section: {s}"));
                }
                if let Some(d) = &opt.env_delimiter {
                    meta.push(format!("env delimiter: {d}"));
                }
                if let Some(d) = &opt.deprecation {
                    meta.push(format!("deprecated: {}", d.message));
                }
                if !opt.possible_values.is_empty() {
                    meta.push(format!("values: {}", opt.possible_values.join(", ")));
                }
                if opt.value_hint != CliValueHintV2::None {
                    meta.push(format!("hint: {:?}", opt.value_hint));
                }
                if let Some(d) = &opt.default_display {
                    meta.push(format!("default: {d}"));
                }
                if let Some(e) = &opt.env_var {
                    meta.push(format!("env: {e}"));
                }
                if !opt.aliases.is_empty() {
                    meta.push(format!("aliases: {}", render_aliases(&opt.aliases)));
                }
                let meta_str = if meta.is_empty() { String::new() } else { format!(" [{}]", meta.join("; ")) };
                let _ = writeln!(out, "{indent}  Option: {short}{long} ({}, {}, {req}{hid}){meta_str}", opt.kind, opt.value_type);
                if let Some(help) = &opt.help {
                    let _ = writeln!(out, "{indent}    {help}");
                }
            }
            for pos in &cmd.positionals {
                let mode = if pos.rest {
                    "rest"
                } else if pos.required {
                    "required"
                } else {
                    "optional"
                };
                let hid = if pos.hidden { ", hidden" } else { "" };
                let _ = writeln!(out, "{indent}  Positional: {} ({}, {mode}{hid})", pos.value_name, pos.value_type);
                if let Some(d) = &pos.default_display {
                    let _ = writeln!(out, "{indent}    Default: {d}");
                }
                if let Some(d) = &pos.deprecation {
                    let _ = writeln!(out, "{indent}    Deprecated: {}", d.message);
                }
                if !pos.possible_values.is_empty() {
                    let _ = writeln!(out, "{indent}    Values: {}", pos.possible_values.join(", "));
                }
                if pos.value_hint != CliValueHintV2::None {
                    let _ = writeln!(out, "{indent}    Hint: {:?}", pos.value_hint);
                }
                if let Some(help) = &pos.help {
                    let _ = writeln!(out, "{indent}    {help}");
                }
            }
            if !cmd.constraints.is_empty() {
                let _ = writeln!(out, "{indent}  Constraints: {}", cmd.constraints.join(", "));
            }
        }
    }
    out
}
