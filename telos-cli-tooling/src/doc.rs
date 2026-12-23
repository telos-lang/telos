//! Deterministic Markdown and Unix `man` (roff) command reference generators.

use std::fmt::Write as _;
use telos_compiler_artifact::cli_schema::{CliOptionKindV1, CliTargetSchemaV2};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DocFormat {
    Markdown,
    Man,
}

impl DocFormat {
    pub fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "markdown" | "md" => Some(Self::Markdown),
            "man" | "roff" => Some(Self::Man),
            _ => None,
        }
    }
}

pub fn render(target: &CliTargetSchemaV2, format: DocFormat) -> String {
    match format {
        DocFormat::Markdown => render_markdown(target),
        DocFormat::Man => render_man(target),
    }
}

fn render_markdown(target: &CliTargetSchemaV2) -> String {
    let mut out = String::new();
    let Some(root) = target.commands.iter().find(|c| !c.hidden && c.id == target.root_command) else {
        return out;
    };
    let _ = writeln!(out, "# `{}`\n", root.name);
    if let Some(summary) = &root.summary {
        let _ = writeln!(out, "{summary}\n");
    }
    for cmd in &target.commands {
        let Some(path) = crate::visible_path(target, cmd) else {
            continue;
        };
        let is_root = cmd.id == root.id;
        if !is_root {
            let _ = writeln!(out, "## `{path}`\n");
            if let Some(summary) = &cmd.summary {
                let _ = writeln!(out, "{summary}\n");
            }
        }
        if let Some(desc) = &cmd.long_description {
            let _ = writeln!(out, "{desc}\n");
        }
        for ex in &cmd.examples {
            let _ = writeln!(out, "    {ex}");
        }
        if let Some(d) = &cmd.deprecation {
            let _ = writeln!(out, "Deprecated. {}\n", d.message);
        }
        if cmd.aliases.iter().any(|a| !a.hidden) {
            let _ = writeln!(
                out,
                "**Aliases:** {}\n",
                cmd.aliases
                    .iter()
                    .filter(|a| !a.hidden)
                    .map(|a| format!("`{}`", a.spelling))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        if !cmd.options.is_empty() {
            let _ = writeln!(out, "### Options\n");
            let _ = writeln!(out, "| Flag | Kind | Type | Required | Default | Env | Description |");
            let _ = writeln!(out, "|---|---|---|---|---|---|---|");
            for opt in &cmd.options {
                if opt.hidden {
                    continue;
                }
                let mut flag = String::new();
                if let Some(s) = opt.short {
                    let _ = write!(flag, "`-{}`, ", s as char);
                }
                if let Some(l) = &opt.long {
                    let _ = write!(flag, "`--{l}`");
                }
                for a in opt.aliases.iter().filter(|a| !a.hidden) {
                    let _ = write!(flag, ", `--{}`", a.spelling);
                }
                let kind = match opt.kind {
                    CliOptionKindV1::Flag => "flag",
                    CliOptionKindV1::CountFlag => "count",
                    CliOptionKindV1::Single => "single",
                    CliOptionKindV1::Repeated => "repeated",
                };
                let req = if opt.required { "yes" } else { "no" };
                let def = opt.default_display.as_deref().unwrap_or("-");
                let env = opt.env_var.as_deref().unwrap_or("-");
                let mut desc = opt.help.clone().unwrap_or_default();
                if let Some(section) = &opt.section {
                    let _ = write!(desc, " ({section})");
                }
                if opt.global {
                    desc.push_str(" (global)");
                }
                if !opt.possible_values.is_empty() {
                    let _ = write!(desc, " Choices {}", opt.possible_values.join(", "));
                }
                if let Some(d) = &opt.deprecation {
                    let _ = write!(desc, " Deprecated. {}", d.message);
                }
                let desc = desc.replace('|', "\\|").replace('\n', " ");
                let _ = writeln!(out, "| {flag} | {kind} | `{}` | {req} | `{def}` | `{env}` | {desc} |", opt.value_type);
            }
            let _ = writeln!(out);
        }
        if !cmd.positionals.is_empty() {
            let _ = writeln!(out, "### Arguments\n");
            for pos in &cmd.positionals {
                if pos.hidden {
                    continue;
                }
                let mode = if pos.rest {
                    "rest"
                } else if pos.required {
                    "required"
                } else {
                    "optional"
                };
                let desc = pos.help.as_deref().unwrap_or("");
                let _ = writeln!(out, "- `<{}>` (`{}`, {mode}) — {desc}", pos.value_name, pos.value_type);
            }
            let _ = writeln!(out);
        }
    }
    out
}

fn roff_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('-', "\\-")
}

fn render_man(target: &CliTargetSchemaV2) -> String {
    let mut out = String::new();
    let Some(root) = target.commands.iter().find(|c| !c.hidden && c.id == target.root_command) else {
        return out;
    };
    let title = root.name.to_ascii_uppercase();
    let ver = root.version.as_deref().unwrap_or("0.1.0");
    let _ = writeln!(out, ".TH {} 1 \"\" \"{}\" \"User Commands\"", roff_escape(&title), roff_escape(ver));
    let _ = writeln!(out, ".SH NAME");
    let _ = writeln!(out, "{} \\- {}", roff_escape(&root.name), roff_escape(root.summary.as_deref().unwrap_or("")));
    let _ = writeln!(out, ".SH OPTIONS");
    for opt in &root.options {
        if opt.hidden {
            continue;
        }
        let mut head = String::new();
        if let Some(s) = opt.short {
            let _ = write!(head, "\\-{}, ", s as char);
        }
        if let Some(l) = &opt.long {
            let _ = write!(head, "\\-\\-{}", roff_escape(l));
        }
        for a in opt.aliases.iter().filter(|a| !a.hidden) {
            let _ = write!(head, ", \\-\\-{}", roff_escape(&a.spelling));
        }
        let _ = writeln!(out, ".TP\n\\fB{head}\\fR\n{}", roff_escape(opt.help.as_deref().unwrap_or("")));
    }
    let subs: Vec<_> = target.commands.iter().filter(|c| !c.hidden && c.parent == Some(root.id)).collect();
    if !subs.is_empty() {
        let _ = writeln!(out, ".SH SUBCOMMANDS");
        for sub in subs {
            let _ = writeln!(
                out,
                ".TP\n\\fB{}\\fR\n{}",
                roff_escape(&sub.name),
                roff_escape(sub.summary.as_deref().unwrap_or(""))
            );
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{DocFormat, render};
    use telos_compiler_artifact::cli_schema::{
        CliAliasV2, CliBindingId, CliCommandId, CliCommandNodeV2, CliDeprecationV2, CliOptionKindV1, CliOptionSpecV2, CliTargetSchemaV2,
    };

    fn sample_target() -> CliTargetSchemaV2 {
        CliTargetSchemaV2 {
            target_name: "demo::Args".into(),
            root_command: CliCommandId(0),
            commands: vec![
                CliCommandNodeV2 {
                    long_description: Some("Extended description".into()),
                    examples: vec!["demo run --mode fast".into()],
                    hidden: false,
                    deprecation: None,
                    source_ref: None,
                    id: CliCommandId(0),
                    parent: None,
                    name: "demo".into(),
                    summary: Some("Demo CLI".into()),
                    version: Some("1.2.3".into()),
                    aliases: vec![],
                    options: vec![
                        CliOptionSpecV2 {
                            section: Some("General".into()),
                            env_delimiter: None,
                            possible_values: vec!["fast".into(), "safe".into()],
                            value_hint: Default::default(),
                            deprecation: Some(CliDeprecationV2 {
                                message: "use --profile".into(),
                                replacement: Some("--profile".into()),
                            }),
                            global: true,
                            binding: CliBindingId(0),
                            canonical_name: "mode".into(),
                            kind: CliOptionKindV1::Single,
                            long: Some("mode".into()),
                            short: Some(b'm'),
                            value_name: Some("MODE".into()),
                            value_type: "String".into(),
                            required: false,
                            hidden: false,
                            default_display: Some("safe".into()),
                            env_var: Some("DEMO_MODE".into()),
                            help: Some("Select a|b mode".into()),
                            aliases: vec![
                                CliAliasV2 {
                                    spelling: "md".into(),
                                    hidden: false,
                                    deprecation: None,
                                },
                                CliAliasV2 {
                                    spelling: "secret-alias".into(),
                                    hidden: true,
                                    deprecation: None,
                                },
                            ],
                        },
                        CliOptionSpecV2 {
                            section: None,
                            env_delimiter: None,
                            possible_values: vec![],
                            value_hint: Default::default(),
                            deprecation: None,
                            global: false,
                            binding: CliBindingId(1),
                            canonical_name: "internal".into(),
                            kind: CliOptionKindV1::Flag,
                            long: Some("internal".into()),
                            short: None,
                            value_name: None,
                            value_type: "Bool".into(),
                            required: false,
                            hidden: true,
                            default_display: None,
                            env_var: None,
                            help: None,
                            aliases: vec![],
                        },
                    ],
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
                    name: "run-task".into(),
                    summary: Some("Run task\\now".into()),
                    version: None,
                    aliases: vec![CliAliasV2 {
                        spelling: "r".into(),
                        hidden: false,
                        deprecation: None,
                    }],
                    options: vec![],
                    positionals: vec![],
                    constraints: vec![],
                },
                CliCommandNodeV2 {
                    long_description: None,
                    examples: vec![],
                    hidden: true,
                    deprecation: None,
                    source_ref: None,
                    id: CliCommandId(2),
                    parent: Some(CliCommandId(0)),
                    name: "hidden-cmd".into(),
                    summary: None,
                    version: None,
                    aliases: vec![],
                    options: vec![],
                    positionals: vec![],
                    constraints: vec![],
                },
            ],
        }
    }

    #[test]
    fn renders_markdown_escaping_and_suppressing_hidden_items() {
        let md = render(&sample_target(), DocFormat::Markdown);
        assert!(md.contains("# `demo`"));
        assert!(md.contains("Select a\\|b mode"));
        assert!(md.contains("(General)"));
        assert!(md.contains("(global)"));
        assert!(md.contains("Choices fast, safe"));
        assert!(md.contains("Deprecated. use --profile"));
        assert!(md.contains("## `demo run-task`"));
        assert!(md.contains("**Aliases:** `r`"));
        assert!(!md.contains("secret-alias"));
        assert!(!md.contains("--internal"));
        assert!(!md.contains("hidden-cmd"));
    }

    #[test]
    fn renders_man_with_roff_escaping_and_suppressing_hidden_items() {
        let man = render(&sample_target(), DocFormat::Man);
        assert!(man.contains(".TH DEMO 1 \"\" \"1.2.3\" \"User Commands\""));
        assert!(man.contains("\\-m, \\-\\-mode, \\-\\-md"));
        assert!(man.contains("run\\-task"));
        assert!(man.contains("Run task\\\\now"));
        assert!(!man.contains("secret-alias"));
        assert!(!man.contains("internal"));
        assert!(!man.contains("hidden\\-cmd"));
    }
}
