//! `telos cli`: source-free shell completions, docs, and compatibility diff over `CLI_SCHEMA`.

use crate::cli::{CliToolArgs, CliToolCommand};
use crate::error::CliError;
use std::path::Path;
use telos_cli_tooling::{
    completions::{self, Shell},
    diff,
    doc::{self, DocFormat},
    load_cli_schema_from_bytes,
};
use telos_compiler_artifact::cli_schema::CliSchemaSectionV2;

fn load_section(path: &Path) -> Result<CliSchemaSectionV2, CliError> {
    let bytes = std::fs::read(path).map_err(|e| CliError::io(format!("failed to read `{}`: {e}", path.display())))?;
    let opt = load_cli_schema_from_bytes(&bytes).map_err(CliError::artifact)?;
    opt.ok_or_else(|| CliError::artifact(format!("artifact `{}` has no statically published CLI schema", path.display())))
}

pub fn run(args: &CliToolArgs) -> Result<u8, CliError> {
    match &args.command {
        CliToolCommand::Completions { artifact, shell, target } => {
            let shell = Shell::parse(shell).ok_or_else(|| CliError::usage(format!("unsupported shell `{shell}` (expected bash, zsh, fish, or powershell)")))?;
            let section = load_section(artifact)?;
            let selected = select_target(&section, target.as_deref())?;
            print!("{}", completions::generate(selected, shell));
            Ok(0)
        }
        CliToolCommand::Doc { artifact, format, target } => {
            let format = DocFormat::parse(format).ok_or_else(|| CliError::usage(format!("unsupported doc format `{format}` (expected markdown or man)")))?;
            let section = load_section(artifact)?;
            let selected = select_target(&section, target.as_deref())?;
            print!("{}", doc::render(selected, format));
            Ok(0)
        }
        CliToolCommand::Diff {
            old_artifact,
            new_artifact,
            format,
            fail_on_breaking,
        } => {
            let old = load_section(old_artifact)?;
            let new = load_section(new_artifact)?;
            let report = diff::diff_sections(&old, &new);
            match format.to_ascii_lowercase().as_str() {
                "json" => {
                    let json = serde_json::to_string_pretty(&report).map_err(|e| CliError::io(e.to_string()))?;
                    println!("{json}");
                }
                "text" | "human" => print!("{}", diff::render_diff_human(&report)),
                other => return Err(CliError::usage(format!("unsupported diff format `{other}` (expected text or json)"))),
            }
            if *fail_on_breaking && report.has_breaking() { Ok(1) } else { Ok(0) }
        }
    }
}

fn select_target<'a>(section: &'a CliSchemaSectionV2, name: Option<&str>) -> Result<&'a telos_compiler_artifact::cli_schema::CliTargetSchemaV2, CliError> {
    if let Some(name) = name {
        return section
            .targets
            .iter()
            .find(|t| t.target_name == name || t.target_name.ends_with(&format!("::{name}")))
            .ok_or_else(|| CliError::usage(format!("CLI target `{name}` not found in artifact")));
    }
    section
        .targets
        .first()
        .ok_or_else(|| CliError::artifact("CLI_SCHEMA section contains no targets"))
}
