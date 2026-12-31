//! Identity-first semantic compatibility diff over `CLI_SCHEMA`.

use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use telos_compiler_artifact::cli_schema::{CliAliasV2, CliCommandNodeV2, CliSchemaSectionV2, CliTargetSchemaV2};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ChangeSeverity {
    Breaking,
    Compatible,
    NeedsReview,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SchemaChange {
    pub severity: ChangeSeverity,
    pub target: String,
    pub command: String,
    pub message: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct SchemaDiffReport {
    pub breaking_count: usize,
    pub compatible_count: usize,
    pub review_count: usize,
    pub changes: Vec<SchemaChange>,
}

impl SchemaDiffReport {
    pub fn has_breaking(&self) -> bool {
        self.breaking_count > 0
    }
}

pub fn diff_sections(old: &CliSchemaSectionV2, new: &CliSchemaSectionV2) -> SchemaDiffReport {
    let mut changes = Vec::new();
    let old_targets: BTreeMap<&str, &CliTargetSchemaV2> = old.targets.iter().map(|t| (t.target_name.as_str(), t)).collect();
    let new_targets: BTreeMap<&str, &CliTargetSchemaV2> = new.targets.iter().map(|t| (t.target_name.as_str(), t)).collect();

    for (name, ot) in &old_targets {
        let Some(nt) = new_targets.get(name) else {
            changes.push(SchemaChange {
                severity: ChangeSeverity::Breaking,
                target: (*name).to_string(),
                command: String::new(),
                message: format!("removed CLI target `{name}`"),
            });
            continue;
        };
        diff_target(ot, nt, &mut changes);
    }
    for name in new_targets.keys() {
        if !old_targets.contains_key(name) {
            changes.push(SchemaChange {
                severity: ChangeSeverity::Compatible,
                target: (*name).to_string(),
                command: String::new(),
                message: format!("added CLI target `{name}`"),
            });
        }
    }

    let breaking_count = changes.iter().filter(|c| c.severity == ChangeSeverity::Breaking).count();
    let compatible_count = changes.iter().filter(|c| c.severity == ChangeSeverity::Compatible).count();
    let review_count = changes.iter().filter(|c| c.severity == ChangeSeverity::NeedsReview).count();
    SchemaDiffReport {
        breaking_count,
        compatible_count,
        review_count,
        changes,
    }
}

fn diff_aliases(old: &[CliAliasV2], new: &[CliAliasV2], current: Option<&str>, target: &str, command: &str, subject: &str, out: &mut Vec<SchemaChange>) {
    for a in old {
        if current == Some(&a.spelling) {
            continue;
        }
        let severity = match new.iter().find(|b| b.spelling == a.spelling) {
            None => ChangeSeverity::Breaking,
            Some(b) if b != a => ChangeSeverity::NeedsReview,
            _ => continue,
        };
        out.push(SchemaChange {
            severity,
            target: target.into(),
            command: command.into(),
            message: format!("{subject} alias `{}` changed or removed", a.spelling),
        });
    }
}

fn command_paths(target: &CliTargetSchemaV2) -> BTreeMap<Vec<&str>, &CliCommandNodeV2> {
    let by_id: BTreeMap<_, _> = target.commands.iter().map(|c| (c.id, c)).collect();
    target
        .commands
        .iter()
        .map(|command| {
            let mut path = vec![command.name.as_str()];
            let mut parent = command.parent;
            while let Some(node) = parent.and_then(|id| by_id.get(&id)) {
                if path.len() >= by_id.len() {
                    break;
                }
                path.push(node.name.as_str());
                parent = node.parent;
            }
            path.reverse();
            (path, command)
        })
        .collect()
}

// Command and binding numbers are local to each section. Source references
// provide the cross-artifact identity where they identify a unique command.
fn match_commands<'a>(
    old: &BTreeMap<Vec<&str>, &CliCommandNodeV2>,
    new: &BTreeMap<Vec<&str>, &'a CliCommandNodeV2>,
) -> BTreeMap<telos_compiler_artifact::cli_schema::CliCommandId, &'a CliCommandNodeV2> {
    let mut matches = BTreeMap::new();
    let mut used = BTreeSet::new();
    for command in old.values() {
        let Some(source) = &command.source_ref else { continue };
        if old.values().filter(|c| c.source_ref.as_ref() == Some(source)).count() != 1 {
            continue;
        }
        let mut candidates = new.values().filter(|c| c.source_ref.as_ref() == Some(source));
        if let Some(candidate) = candidates.next().filter(|_| candidates.next().is_none()) {
            matches.insert(command.id, *candidate);
            used.insert(candidate.id);
        }
    }
    for (path, command) in old {
        if matches.contains_key(&command.id) {
            continue;
        }
        let candidate = new.get(path).copied().filter(|c| !used.contains(&c.id)).or_else(|| {
            let parent = &path[..path.len().saturating_sub(1)];
            let old_name = *path.last()?;
            let mut candidates = new.iter().filter_map(|(new_path, c)| {
                (new_path.len() == path.len()
                    && &new_path[..new_path.len().saturating_sub(1)] == parent
                    && !used.contains(&c.id)
                    && c.aliases.iter().any(|a| a.spelling == old_name))
                .then_some(*c)
            });
            let first = candidates.next()?;
            candidates.next().is_none().then_some(first)
        });
        if let Some(candidate) = candidate {
            matches.insert(command.id, candidate);
            used.insert(candidate.id);
        }
    }
    matches
}

fn diff_target(old: &CliTargetSchemaV2, new: &CliTargetSchemaV2, out: &mut Vec<SchemaChange>) {
    let old_cmds = command_paths(old);
    let new_cmds = command_paths(new);
    let matches = match_commands(&old_cmds, &new_cmds);
    let matched_new: BTreeSet<_> = matches.values().map(|c| c.id).collect();

    for (path, oc) in &old_cmds {
        let cname = path.join(" ");
        let matched = matches.get(&oc.id).copied();
        let Some(nc) = matched else {
            out.push(SchemaChange {
                severity: ChangeSeverity::Breaking,
                target: old.target_name.clone(),
                command: cname.clone(),
                message: format!("removed command `{cname}`"),
            });
            continue;
        };
        // Parent IDs are section-local too. Compare the matched parent identities.
        let same_parent = match (oc.parent, nc.parent) {
            (None, None) => true,
            (Some(old_parent), Some(new_parent)) => matches.get(&old_parent).is_some_and(|parent| parent.id == new_parent),
            _ => false,
        };
        if !same_parent {
            out.push(SchemaChange {
                severity: ChangeSeverity::Breaking,
                target: old.target_name.clone(),
                command: cname.clone(),
                message: format!("moved command `{cname}` to a different parent"),
            });
        }
        if nc.name != oc.name {
            let retained = nc.aliases.iter().any(|a| a.spelling == oc.name);
            out.push(SchemaChange {
                severity: if retained { ChangeSeverity::Compatible } else { ChangeSeverity::Breaking },
                target: old.target_name.clone(),
                command: cname.clone(),
                message: format!("renamed command `{}` to `{}`", oc.name, nc.name),
            });
        }
        diff_aliases(&oc.aliases, &nc.aliases, Some(&nc.name), &old.target_name, &cname, "command", out);
        if oc.hidden != nc.hidden
            || oc.deprecation != nc.deprecation
            || oc.constraints != nc.constraints
            || oc.summary != nc.summary
            || oc.long_description != nc.long_description
            || oc.version != nc.version
            || oc.examples != nc.examples
        {
            out.push(SchemaChange {
                severity: ChangeSeverity::NeedsReview,
                target: old.target_name.clone(),
                command: cname.clone(),
                message: "command metadata or constraints changed".into(),
            });
        }
        let old_opts: BTreeMap<&str, _> = oc.options.iter().map(|o| (o.canonical_name.as_str(), o)).collect();
        let new_opts: BTreeMap<&str, _> = nc.options.iter().map(|o| (o.canonical_name.as_str(), o)).collect();

        for (oname, oo) in &old_opts {
            let Some(no) = new_opts.get(oname) else {
                out.push(SchemaChange {
                    severity: ChangeSeverity::Breaking,
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("removed option `{oname}`"),
                });
                continue;
            };
            diff_aliases(&oo.aliases, &no.aliases, no.long.as_deref(), &old.target_name, &cname, oname, out);
            if oo.hidden != no.hidden
                || oo.global != no.global
                || oo.deprecation != no.deprecation
                || oo.env_delimiter != no.env_delimiter
                || oo.possible_values != no.possible_values
            {
                out.push(SchemaChange {
                    severity: ChangeSeverity::NeedsReview,
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("option `{oname}` metadata changed"),
                });
            }
            if oo.long != no.long {
                let retained = oo.long.as_ref().is_some_and(|l| no.aliases.iter().any(|a| &a.spelling == l));
                out.push(SchemaChange {
                    severity: if retained { ChangeSeverity::Compatible } else { ChangeSeverity::Breaking },
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("option `{oname}` renamed from {:?} to {:?}", oo.long, no.long),
                });
            }
            if !oo.required && no.required {
                out.push(SchemaChange {
                    severity: ChangeSeverity::Breaking,
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("option `{oname}` changed from optional to required"),
                });
            }
            if oo.kind != no.kind
                || oo.value_type != no.value_type
                || (oo.short.is_some() && oo.short != no.short)
                || (!no.possible_values.is_empty() && (oo.possible_values.is_empty() || oo.possible_values.iter().any(|v| !no.possible_values.contains(v))))
            {
                out.push(SchemaChange {
                    severity: ChangeSeverity::Breaking,
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("option `{oname}` changed its accepted syntax or values"),
                });
            }
            if oo.default_display != no.default_display {
                out.push(SchemaChange {
                    severity: ChangeSeverity::NeedsReview,
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("option `{oname}` default changed from {:?} to {:?}", oo.default_display, no.default_display),
                });
            }
            if oo.env_var != no.env_var {
                out.push(SchemaChange {
                    severity: ChangeSeverity::NeedsReview,
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("option `{oname}` env fallback changed from {:?} to {:?}", oo.env_var, no.env_var),
                });
            }
            if oo.help != no.help {
                out.push(SchemaChange {
                    severity: ChangeSeverity::NeedsReview,
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("option `{oname}` help text changed"),
                });
            }
        }
        for (oname, no) in &new_opts {
            if !old_opts.contains_key(oname) {
                out.push(SchemaChange {
                    severity: if no.required { ChangeSeverity::Breaking } else { ChangeSeverity::Compatible },
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("added {} option `{oname}`", if no.required { "required" } else { "optional" }),
                });
            }
        }

        for (idx, op) in oc.positionals.iter().enumerate() {
            match nc.positionals.get(idx) {
                None => out.push(SchemaChange {
                    severity: ChangeSeverity::Breaking,
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("removed positional `{}` at index {idx}", op.canonical_name),
                }),
                Some(np)
                    if np.canonical_name != op.canonical_name
                        || np.rest != op.rest
                        || np.value_type != op.value_type
                        || (!op.required && np.required)
                        || (!np.possible_values.is_empty()
                            && (op.possible_values.is_empty() || op.possible_values.iter().any(|v| !np.possible_values.contains(v)))) =>
                {
                    out.push(SchemaChange {
                        severity: ChangeSeverity::Breaking,
                        target: old.target_name.clone(),
                        command: cname.clone(),
                        message: format!(
                            "positional at index {idx} changed incompatibly (`{}` -> `{}`)",
                            op.canonical_name, np.canonical_name
                        ),
                    });
                }
                Some(np) if np != op => out.push(SchemaChange {
                    severity: ChangeSeverity::NeedsReview,
                    target: old.target_name.clone(),
                    command: cname.clone(),
                    message: format!("positional at index {idx} changed metadata"),
                }),
                _ => {}
            }
        }
        for np in nc.positionals.iter().skip(oc.positionals.len()) {
            out.push(SchemaChange {
                severity: if np.required { ChangeSeverity::Breaking } else { ChangeSeverity::Compatible },
                target: old.target_name.clone(),
                command: cname.clone(),
                message: format!("added positional `{}`", np.canonical_name),
            });
        }
    }
    for (path, command) in &new_cmds {
        let cname = path.join(" ");
        if !matched_new.contains(&command.id) {
            out.push(SchemaChange {
                severity: ChangeSeverity::Compatible,
                target: old.target_name.clone(),
                command: cname.clone(),
                message: format!("added command `{cname}`"),
            });
        }
    }
}

pub fn render_diff_human(report: &SchemaDiffReport) -> String {
    if report.changes.is_empty() {
        return "no CLI schema changes\n".to_string();
    }
    let mut out = format!(
        "CLI schema diff: {} breaking, {} compatible, {} needs review\n",
        report.breaking_count, report.compatible_count, report.review_count
    );
    for c in &report.changes {
        let tag = match c.severity {
            ChangeSeverity::Breaking => "BREAKING",
            ChangeSeverity::Compatible => "COMPATIBLE",
            ChangeSeverity::NeedsReview => "REVIEW",
        };
        let scope = if c.command.is_empty() {
            c.target.clone()
        } else {
            format!("{} :: {}", c.target, c.command)
        };
        out.push_str(&format!("  [{tag}] {scope}: {}\n", c.message));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_compiler_artifact::cli_schema::{CliBindingId, CliCommandId, CliOptionKindV1, CliOptionSpecV2};

    #[test]
    fn classifies_breaking_compatible_and_review_changes() {
        let base_opt = CliOptionSpecV2 {
            section: Default::default(),
            env_delimiter: Default::default(),
            possible_values: Default::default(),
            value_hint: Default::default(),
            deprecation: Default::default(),
            global: Default::default(),
            binding: CliBindingId(0),
            canonical_name: "port".into(),
            kind: CliOptionKindV1::Single,
            long: Some("port".into()),
            short: Some(b'p'),
            value_name: Some("PORT".into()),
            value_type: "Int".into(),
            required: false,
            hidden: false,
            default_display: Some("8080".into()),
            env_var: None,
            help: Some("Port".into()),
            aliases: vec![],
        };
        let make = |opts: Vec<CliOptionSpecV2>| CliSchemaSectionV2 {
            targets: vec![CliTargetSchemaV2 {
                target_name: "app::Args".into(),
                root_command: CliCommandId(0),
                commands: vec![CliCommandNodeV2 {
                    long_description: Default::default(),
                    examples: Default::default(),
                    hidden: Default::default(),
                    deprecation: Default::default(),
                    source_ref: Default::default(),
                    id: CliCommandId(0),
                    parent: None,
                    name: "app".into(),
                    summary: None,
                    version: None,
                    aliases: vec![],
                    options: opts,
                    positionals: vec![],
                    constraints: vec![],
                }],
            }],
        };

        let old = make(vec![base_opt.clone()]);
        let mut nested = old.clone();
        let cmds = &mut nested.targets[0].commands;
        for (id, parent, name) in [(1, 0, "left"), (2, 0, "right"), (3, 1, "show"), (4, 2, "show")] {
            cmds.push(CliCommandNodeV2 {
                id: CliCommandId(id),
                parent: Some(CliCommandId(parent)),
                name: name.into(),
                ..cmds[0].clone()
            });
        }
        let mut changed = nested.clone();
        changed.targets[0].commands[3].options.clear();
        let nested_diff = diff_sections(&nested, &changed);
        assert_eq!(nested_diff.breaking_count, 1);
        assert_eq!(nested_diff.changes[0].command, "app left show");
        let mut req_opt = base_opt.clone();
        req_opt.required = true;
        req_opt.default_display = Some("9090".into());
        let extra = CliOptionSpecV2 {
            section: Default::default(),
            env_delimiter: Default::default(),
            possible_values: Default::default(),
            value_hint: Default::default(),
            deprecation: Default::default(),
            global: Default::default(),
            binding: CliBindingId(1),
            canonical_name: "verbose".into(),
            kind: CliOptionKindV1::Flag,
            long: Some("verbose".into()),
            short: Some(b'v'),
            value_name: None,
            value_type: "Bool".into(),
            required: false,
            hidden: false,
            default_display: None,
            env_var: None,
            help: None,
            aliases: vec![],
        };
        let new = make(vec![req_opt, extra]);
        let report = diff_sections(&old, &new);
        assert_eq!(report.breaking_count, 1);
        assert_eq!(report.compatible_count, 1);
        assert_eq!(report.review_count, 1);
    }

    #[test]
    fn command_rename_with_retained_alias_is_compatible() {
        use telos_compiler_artifact::cli_schema::CliAliasV2;
        let base = CliSchemaSectionV2 {
            targets: vec![CliTargetSchemaV2 {
                target_name: "app::Args".into(),
                root_command: CliCommandId(0),
                commands: vec![
                    CliCommandNodeV2 {
                        long_description: None,
                        examples: vec![],
                        hidden: false,
                        deprecation: None,
                        source_ref: None,
                        id: CliCommandId(0),
                        parent: None,
                        name: "app".into(),
                        summary: None,
                        version: None,
                        aliases: vec![],
                        options: vec![],
                        positionals: vec![],
                        constraints: vec![],
                    },
                    CliCommandNodeV2 {
                        long_description: None,
                        examples: vec![],
                        hidden: false,
                        deprecation: None,
                        source_ref: None,
                        id: CliCommandId(1),
                        parent: Some(CliCommandId(0)),
                        name: "run".into(),
                        summary: None,
                        version: None,
                        aliases: vec![],
                        options: vec![],
                        positionals: vec![],
                        constraints: vec![],
                    },
                ],
            }],
        };
        let mut renamed = base.clone();
        renamed.targets[0].commands[1].name = "exec".into();
        renamed.targets[0].commands[1].aliases.push(CliAliasV2 {
            spelling: "run".into(),
            hidden: false,
            deprecation: None,
        });
        let report = diff_sections(&base, &renamed);
        assert_eq!(report.breaking_count, 0);
        assert!(
            report
                .changes
                .iter()
                .any(|c| c.severity == ChangeSeverity::Compatible && c.message.contains("renamed command"))
        );

        // The source identity survives a spelling change even without an alias.
        let mut identified = base.clone();
        identified.targets[0].commands[1].source_ref = Some(telos_compiler_artifact::cli_schema::CliSourceRefV2 {
            module: "app".into(),
            declaration: "Run".into(),
            member: None,
        });
        let mut changed = identified.clone();
        changed.targets[0].commands[1].name = "exec".into();
        changed.targets[0].commands[1].id = CliCommandId(7);
        let report = diff_sections(&identified, &changed);
        assert_eq!(report.breaking_count, 1);
        assert!(report.changes[0].message.contains("renamed command"));
        assert_eq!(report.compatible_count, 0);

        let mut moved = identified.clone();
        let mut group = moved.targets[0].commands[1].clone();
        group.id = CliCommandId(2);
        group.name = "tools".into();
        group.source_ref = None;
        moved.targets[0].commands[1].parent = Some(group.id);
        moved.targets[0].commands.push(group);
        let report = diff_sections(&identified, &moved);
        assert!(
            report
                .changes
                .iter()
                .any(|c| c.severity == ChangeSeverity::Breaking && c.message.contains("moved command"))
        );
    }

    #[test]
    fn positional_choice_narrowing_is_breaking_and_widening_is_review() {
        use telos_compiler_artifact::cli_schema::CliPositionalSpecV2;
        let make = |choices: Vec<&str>| CliSchemaSectionV2 {
            targets: vec![CliTargetSchemaV2 {
                target_name: "app::Args".into(),
                root_command: CliCommandId(0),
                commands: vec![CliCommandNodeV2 {
                    long_description: None,
                    examples: vec![],
                    hidden: false,
                    deprecation: None,
                    source_ref: None,
                    id: CliCommandId(0),
                    parent: None,
                    name: "app".into(),
                    summary: None,
                    version: None,
                    aliases: vec![],
                    options: vec![],
                    positionals: vec![CliPositionalSpecV2 {
                        binding: CliBindingId(0),
                        canonical_name: "mode".into(),
                        value_name: "MODE".into(),
                        value_type: "String".into(),
                        required: true,
                        rest: false,
                        hidden: false,
                        possible_values: choices.into_iter().map(str::to_string).collect(),
                        value_hint: Default::default(),
                        default_display: None,
                        deprecation: None,
                        help: None,
                    }],
                    constraints: vec![],
                }],
            }],
        };
        let old = make(vec!["fast", "safe"]);
        let narrowed = make(vec!["fast"]);
        let widened = make(vec!["fast", "safe", "debug"]);
        assert_eq!(diff_sections(&old, &narrowed).breaking_count, 1);
        let widened_report = diff_sections(&old, &widened);
        assert_eq!(widened_report.breaking_count, 0);
        assert_eq!(widened_report.review_count, 1);
    }
}
