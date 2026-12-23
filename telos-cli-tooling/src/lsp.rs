//! Editor presentation for compiler-derived command schemas.
use telos_compiler_artifact::cli_schema::CliCommandNodeV2;

pub fn attribute_completions(line: &str) -> Option<impl Iterator<Item = &'static str> + '_> {
    let prefix = line.trim_start().strip_prefix("@cli.")?;
    if !prefix.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    Some(
        [
            "flag",
            "countFlag",
            "option",
            "argument",
            "rest",
            "flatten",
            "required",
            "short",
            "long",
            "alias",
            "hiddenAlias",
            "deprecated",
            "global",
            "valueName",
            "help",
            "longHelp",
            "version",
            "example",
            "section",
            "env",
            "envDelimiter",
            "valueHint",
            "possibleValues",
            "hidden",
            "defaultValue",
        ]
        .into_iter()
        .filter(move |name| name.starts_with(prefix)),
    )
}

pub fn hover(cmd: &CliCommandNodeV2, field: Option<&str>) -> Option<String> {
    let mut lines = vec![format!("Command `{}`", cmd.name)];
    if let Some(name) = field {
        if let Some(o) = cmd.options.iter().find(|o| o.canonical_name == name) {
            let mut flags = vec![];
            if let Some(s) = o.short {
                flags.push(format!("-{}", s as char));
            }
            if let Some(l) = &o.long {
                flags.push(format!("--{l}"));
            }
            lines.push(format!(
                "`{}` · `{}` · {}",
                flags.join(", "),
                o.value_type,
                if o.required { "required" } else { "optional" }
            ));
            lines.extend(o.help.clone());
            if let Some(d) = &o.default_display {
                lines.push(format!("Default `{d}`"));
            }
            if let Some(e) = &o.env_var {
                lines.push(format!("Environment `{e}`"));
            }
            if !o.possible_values.is_empty() {
                lines.push(format!("Values {}", o.possible_values.join(", ")));
            }
        } else {
            let p = cmd.positionals.iter().find(|p| p.canonical_name == name)?;
            lines.push(format!(
                "`<{}>` · `{}` · {}",
                p.value_name,
                p.value_type,
                if p.rest {
                    "rest"
                } else if p.required {
                    "required"
                } else {
                    "optional"
                }
            ));
            lines.extend(p.help.clone());
        }
    } else {
        lines.extend(cmd.summary.clone());
        lines.extend(cmd.long_description.clone());
        lines.extend(cmd.examples.iter().map(|e| format!("`{e}`")));
    }
    Some(lines.join("\n\n"))
}

#[test]
fn qualified_cli_attributes_only() {
    assert_eq!(attribute_completions("  @cli.env").unwrap().collect::<Vec<_>>(), ["env", "envDelimiter"]);
    assert!(attribute_completions("// @cli.").is_none());
    assert!(attribute_completions("@cli.help(").is_none());
}
