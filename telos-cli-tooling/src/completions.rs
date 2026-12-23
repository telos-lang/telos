//! Deterministic shell completion script generators (Bash, Zsh, Fish, PowerShell).

use std::fmt::Write as _;
use telos_compiler_artifact::cli_schema::{CliCommandNodeV2, CliOptionKindV1, CliTargetSchemaV2};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    PowerShell,
}

impl Shell {
    pub fn parse(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "bash" => Some(Self::Bash),
            "zsh" => Some(Self::Zsh),
            "fish" => Some(Self::Fish),
            "powershell" | "pwsh" => Some(Self::PowerShell),
            _ => None,
        }
    }
}

pub fn generate(target: &CliTargetSchemaV2, shell: Shell) -> String {
    match shell {
        Shell::Bash => generate_bash(target),
        Shell::Zsh => generate_zsh(target),
        Shell::Fish => generate_fish(target),
        Shell::PowerShell => generate_powershell(target),
    }
}

fn root_cmd(target: &CliTargetSchemaV2) -> Option<&CliCommandNodeV2> {
    target.commands.iter().find(|c| !c.hidden && c.id == target.root_command)
}

fn subcommands<'a>(target: &'a CliTargetSchemaV2, parent: &CliCommandNodeV2) -> Vec<&'a CliCommandNodeV2> {
    target.commands.iter().filter(|c| !c.hidden && c.parent == Some(parent.id)).collect()
}

fn sanitize_ident(name: &str) -> String {
    name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

fn escape_single(s: &str) -> String {
    s.replace('\'', "'\\''")
}

fn escape_fish(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'").replace('\n', " ")
}

fn escape_ps_single(s: &str) -> String {
    s.replace('\'', "''").replace('\n', " ")
}

fn escape_zsh_desc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\'', "'\\''")
        .replace('[', "\\[")
        .replace(']', "\\]")
        .replace(':', "\\:")
        .replace('\n', " ")
}

fn command_words(target: &CliTargetSchemaV2, cmd: &CliCommandNodeV2) -> Vec<String> {
    let mut words = vec!["--help".to_string(), "-h".to_string()];
    if cmd.version.is_some() {
        words.push("--version".to_string());
    }
    for opt in &cmd.options {
        if opt.hidden {
            continue;
        }
        if let Some(long) = &opt.long {
            words.push(format!("--{long}"));
        }
        if let Some(short) = opt.short {
            words.push(format!("-{}", short as char));
        }
        for alias in opt.aliases.iter().filter(|a| !a.hidden) {
            let alias = &alias.spelling;
            words.push(format!("--{alias}"));
        }
    }
    for sub in subcommands(target, cmd) {
        words.push(sub.name.clone());
        for alias in sub.aliases.iter().filter(|a| !a.hidden) {
            let alias = &alias.spelling;
            words.push(alias.clone());
        }
    }
    words
}

fn generate_bash(target: &CliTargetSchemaV2) -> String {
    let Some(root) = root_cmd(target) else {
        return String::new();
    };
    let fn_name = format!("_{}_completions", sanitize_ident(&root.name));
    let mut out = String::new();
    let _ = writeln!(out, "{fn_name}() {{");
    let _ = writeln!(out, "  local cur=\"${{COMP_WORDS[COMP_CWORD]}}\"");
    let _ = writeln!(out, "  local cmd=\"\"");
    let _ = writeln!(out, "  if [[ $COMP_CWORD -ge 2 ]]; then cmd=\"${{COMP_WORDS[1]}}\"; fi");
    let _ = writeln!(out, "  case \"$cmd\" in");
    for sub in subcommands(target, root) {
        let words = command_words(target, sub).join(" ");
        let _ = writeln!(out, "    {})", escape_single(&sub.name));
        let _ = writeln!(out, "      COMPREPLY=( $(compgen -W '{}' -- \"$cur\") )", escape_single(&words));
        let _ = writeln!(out, "      return 0 ;;");
    }
    let root_words = command_words(target, root).join(" ");
    let _ = writeln!(out, "    *)");
    let _ = writeln!(out, "      COMPREPLY=( $(compgen -W '{}' -- \"$cur\") )", escape_single(&root_words));
    let _ = writeln!(out, "      return 0 ;;");
    let _ = writeln!(out, "  esac");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out, "complete -F {fn_name} '{}'", escape_single(&root.name));
    out
}

fn generate_zsh(target: &CliTargetSchemaV2) -> String {
    let Some(root) = root_cmd(target) else {
        return String::new();
    };
    let fn_name = format!("_{}", sanitize_ident(&root.name));
    let mut out = String::new();
    let _ = writeln!(out, "#compdef {}", root.name);
    let _ = writeln!(out, "{fn_name}() {{");
    let _ = writeln!(out, "  local -a opts");
    let _ = writeln!(out, "  opts=(");
    let _ = writeln!(out, "    '--help[Show help]'");
    let _ = writeln!(out, "    '-h[Show help]'");
    if root.version.is_some() {
        let _ = writeln!(out, "    '--version[Show version]'");
    }
    for opt in &root.options {
        if opt.hidden {
            continue;
        }
        let desc = escape_zsh_desc(opt.help.as_deref().unwrap_or(""));
        if let Some(long) = &opt.long {
            let _ = writeln!(out, "    '--{long}[{desc}]'");
        }
        for alias in opt.aliases.iter().filter(|a| !a.hidden) {
            let _ = writeln!(out, "    '--{}[{desc}]'", escape_zsh_desc(&alias.spelling));
        }
        if let Some(short) = opt.short {
            let _ = writeln!(out, "    '-{}[{desc}]'", short as char);
        }
    }
    for sub in subcommands(target, root) {
        for alias in sub.aliases.iter().filter(|a| !a.hidden) {
            let _ = writeln!(out, "    '{}:alias'", escape_zsh_desc(&alias.spelling));
        }
        let desc = escape_zsh_desc(sub.summary.as_deref().unwrap_or(""));
        let _ = writeln!(out, "    '{}:{desc}'", escape_zsh_desc(&sub.name));
    }
    let _ = writeln!(out, "  )");
    let _ = writeln!(out, "  _describe 'command' opts");
    let _ = writeln!(out, "}}");
    let _ = writeln!(out, "{fn_name} \"$@\"");
    out
}

fn generate_fish(target: &CliTargetSchemaV2) -> String {
    let Some(root) = root_cmd(target) else {
        return String::new();
    };
    let prog = escape_fish(&root.name);
    let mut out = String::new();
    let _ = writeln!(out, "complete -c '{prog}' -l help -s h -d 'Show help'");
    if root.version.is_some() {
        let _ = writeln!(out, "complete -c '{prog}' -l version -d 'Show version'");
    }
    for cmd in &target.commands {
        if crate::visible_path(target, cmd).is_none() {
            continue;
        }
        let is_root = cmd.id == root.id;
        let cond = if is_root {
            String::new()
        } else {
            format!(" -n '__fish_seen_subcommand_from {}'", escape_fish(&cmd.name))
        };
        for opt in &cmd.options {
            if opt.hidden {
                continue;
            }
            let mut line = format!("complete -c '{prog}'{cond}");
            if let Some(long) = &opt.long {
                let _ = write!(line, " -l '{}'", escape_fish(long));
            }
            for a in opt.aliases.iter().filter(|a| !a.hidden) {
                let _ = write!(line, " -l '{}'", escape_fish(&a.spelling));
            }
            if let Some(short) = opt.short {
                let _ = write!(line, " -s {}", short as char);
            }
            if matches!(opt.kind, CliOptionKindV1::Single | CliOptionKindV1::Repeated) {
                line.push_str(" -r");
            }
            if let Some(help) = &opt.help {
                let _ = write!(line, " -d '{}'", escape_fish(help));
            }
            let _ = writeln!(out, "{line}");
        }
        if is_root {
            for sub in subcommands(target, root) {
                for a in sub.aliases.iter().filter(|a| !a.hidden) {
                    let _ = writeln!(out, "complete -c '{prog}' -f -n '__fish_use_subcommand' -a '{}'", escape_fish(&a.spelling));
                }
                let desc = escape_fish(sub.summary.as_deref().unwrap_or(""));
                let _ = writeln!(
                    out,
                    "complete -c '{prog}' -f -n '__fish_use_subcommand' -a '{}' -d '{desc}'",
                    escape_fish(&sub.name)
                );
            }
        }
    }
    out
}

fn generate_powershell(target: &CliTargetSchemaV2) -> String {
    let Some(root) = root_cmd(target) else {
        return String::new();
    };
    let mut out = String::new();
    let _ = writeln!(
        out,
        "Register-ArgumentCompleter -Native -CommandName '{}' -ScriptBlock {{",
        escape_ps_single(&root.name)
    );
    let _ = writeln!(out, "  param($wordToComplete, $commandAst, $cursorPosition)");
    let _ = writeln!(out, "  $items = @(");
    for word in command_words(target, root) {
        let _ = writeln!(out, "    '{}'", escape_ps_single(&word));
    }
    let _ = writeln!(out, "  )");
    let _ = writeln!(out, "  $items | Where-Object {{ $_ -like \"$wordToComplete*\" }}");
    let _ = writeln!(out, "}}");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_compiler_artifact::cli_schema::{CliBindingId, CliCommandId, CliOptionSpecV2};

    fn sample() -> CliTargetSchemaV2 {
        CliTargetSchemaV2 {
            target_name: "demo::App".into(),
            root_command: CliCommandId(0),
            commands: vec![
                CliCommandNodeV2 {
                    long_description: Default::default(),
                    examples: Default::default(),
                    hidden: Default::default(),
                    deprecation: Default::default(),
                    source_ref: Default::default(),
                    id: CliCommandId(0),
                    parent: None,
                    name: "demo".into(),
                    summary: Some("Demo CLI".into()),
                    version: Some("1.0.0".into()),
                    aliases: vec![],
                    options: vec![CliOptionSpecV2 {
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
                        env_var: Some("DEMO_PORT".into()),
                        help: Some("Port: tcp's \"listen\"".into()),
                        aliases: vec![],
                    }],
                    positionals: vec![],
                    constraints: vec![],
                },
                CliCommandNodeV2 {
                    long_description: Default::default(),
                    examples: Default::default(),
                    hidden: Default::default(),
                    deprecation: Default::default(),
                    source_ref: Default::default(),
                    id: CliCommandId(1),
                    parent: Some(CliCommandId(0)),
                    name: "run".into(),
                    summary: Some("Run app".into()),
                    version: None,
                    aliases: vec![telos_compiler_artifact::cli_schema::CliAliasV2 {
                        spelling: "r".into(),
                        hidden: false,
                        deprecation: None,
                    }],
                    options: vec![],
                    positionals: vec![],
                    constraints: vec![],
                },
            ],
        }
    }

    #[test]
    fn generates_all_four_shells_with_escaping() {
        let t = sample();
        let bash = generate(&t, Shell::Bash);
        assert!(bash.contains("complete -F _demo_completions 'demo'"));
        assert!(bash.contains("--port"));
        assert!(bash.contains("run"));

        let zsh = generate(&t, Shell::Zsh);
        assert!(zsh.contains("#compdef demo"));
        assert!(zsh.contains("\\:"));

        let fish = generate(&t, Shell::Fish);
        assert!(fish.contains("complete -c 'demo' -l 'port' -s p -r"));
        assert!(fish.contains("\\'"));

        let ps = generate(&t, Shell::PowerShell);
        assert!(ps.contains("Register-ArgumentCompleter -Native -CommandName 'demo'"));
    }

    #[test]
    fn suppresses_hidden_subtrees_and_aliases() {
        let mut target = sample();
        target.commands[1].aliases[0].spelling = "private-alias".into();
        target.commands[1].aliases[0].hidden = true;
        for shell in [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell] {
            assert!(!generate(&target, shell).contains("private-alias"));
        }
        target.commands[1].name = "secret-command".into();
        target.commands[1].hidden = true;
        for shell in [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell] {
            assert!(!generate(&target, shell).contains("secret-command"));
        }
    }

    #[test]
    fn handles_escaping_corpus_across_all_shells() {
        let mut target = sample();
        target.commands[0].options[0].help = Some("Pick 'a': [b]\\c\nline2".into());
        let zsh = generate(&target, Shell::Zsh);
        assert!(zsh.contains("\\[b\\]\\\\c line2"));
        assert!(zsh.contains("'\\''a'\\''"));
        let fish = generate(&target, Shell::Fish);
        assert!(fish.contains("\\'a\\'"));
        assert!(fish.contains("\\\\c line2"));
        assert!(fish.contains("-d 'Pick"));
    }

    #[test]
    fn renders_subcommand_aliases_and_preserves_nested_nodes_in_fish() {
        let mut target = sample();
        target.commands.push(CliCommandNodeV2 {
            long_description: Default::default(),
            examples: Default::default(),
            hidden: false,
            deprecation: Default::default(),
            source_ref: Default::default(),
            id: CliCommandId(2),
            parent: Some(CliCommandId(1)),
            name: "deep".into(),
            summary: Some("Nested leaf".into()),
            version: None,
            aliases: vec![],
            options: vec![CliOptionSpecV2 {
                section: Default::default(),
                env_delimiter: Default::default(),
                possible_values: Default::default(),
                value_hint: Default::default(),
                deprecation: Default::default(),
                global: Default::default(),
                binding: CliBindingId(1),
                canonical_name: "force".into(),
                kind: CliOptionKindV1::Flag,
                long: Some("force".into()),
                short: Some(b'f'),
                value_name: None,
                value_type: "Bool".into(),
                required: false,
                hidden: false,
                default_display: None,
                env_var: None,
                help: Some("Force action".into()),
                aliases: vec![],
            }],
            positionals: vec![],
            constraints: vec![],
        });
        let bash = generate(&target, Shell::Bash);
        assert!(bash.contains("run)"));
        assert!(bash.contains("deep"));
        let fish = generate(&target, Shell::Fish);
        assert!(fish.contains("__fish_use_subcommand' -a 'r'"));
        assert!(fish.contains("__fish_seen_subcommand_from deep"));
    }
}
