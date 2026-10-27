//! `telos doc`: render, and check, Telosdoc documentation.
//!
//! Documentation comes from one of two places. A compiled `.telosc` is read
//! source-free from its `PRESENTATION` section; resolved package sources are
//! captured the same way `telos compile` does, retaining every documented
//! declaration. Either way the result is data first (`DocModel`) and
//! rendered second.

use crate::cli::{DocArgs, DocFormat, DocSource};
use crate::error::CliError;
use crate::input::prepare_documentation;
use phalcom_compiler_artifact::container::TeloscContainerView;
use phalcom_compiler_artifact::identity::TeloscPackageIdentity;
use phalcom_compiler_artifact::limits::ValidationLimits;
use phalcom_compiler_artifact::presentation::{DocumentationRetentionV1, PortableDocDirectiveV1, PortableDocumentationRecordV1, PresentationSectionV1};
use phalcom_core::modules::{ArtifactPresentationPolicy, PackageDocDiagnostic, load_artifact_presentation};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use telos_doc_site::label::{owner_label, reference_label};
use telos_doc_site::{CompilerDiagnostic, PackageLabel, SiteInput, SiteLimits};

/// One rendered documentation entry.
struct Entry {
    kind: &'static str,
    name: String,
    summary: Option<String>,
    body: String,
    directives: Vec<(&'static str, String, String)>,
    examples: Vec<(String, String)>,
}

/// Everything a rendering needs.
struct DocModel {
    source: String,
    retention: DocumentationRetentionV1,
    documented: u32,
    total: u32,
    entries: Vec<Entry>,
    diagnostics: Vec<PackageDocDiagnostic>,
    /// The retained records, for the site generator.
    section: PresentationSectionV1,
    /// The package the documentation belongs to.
    package: PackageLabel,
}

fn entry_of(record: &PortableDocumentationRecordV1) -> Entry {
    let (kind, name) = owner_label(&record.owner);
    let kind = kind.as_str();
    let summary = record.summary.as_deref().filter(|summary| !summary.is_empty()).map(str::to_owned);
    // A body that repeats its own summary is shown once.
    let body = record.body_markdown.trim();
    let body = match &summary {
        Some(summary) => body.strip_prefix(summary.as_str()).unwrap_or(body).trim_start().to_owned(),
        None => body.to_owned(),
    };
    let directives = record
        .directives
        .iter()
        .map(|directive| match directive {
            PortableDocDirectiveV1::Param { authored_name, description } => ("param", authored_name.to_string(), description.to_string()),
            PortableDocDirectiveV1::TypeParam { authored_name, description } => ("typeparam", authored_name.to_string(), description.to_string()),
            PortableDocDirectiveV1::Returns { description } => ("returns", String::new(), description.to_string()),
            PortableDocDirectiveV1::Raises { target, description } => ("raises", reference_label(target), description.to_string()),
            PortableDocDirectiveV1::See { targets } => ("see", targets.iter().map(reference_label).collect::<Vec<_>>().join(", "), String::new()),
        })
        .collect();
    let examples = record
        .examples
        .iter()
        .map(|example| {
            (
                if example.language.is_empty() {
                    "phalcom".to_owned()
                } else {
                    example.language.to_string()
                },
                example.source.to_string(),
            )
        })
        .collect();
    Entry {
        kind,
        name,
        summary,
        body,
        directives,
        examples,
    }
}

fn model_of(source: String, package: PackageLabel, section: &PresentationSectionV1, diagnostics: Vec<PackageDocDiagnostic>) -> DocModel {
    let mut entries = section.records.iter().map(entry_of).collect::<Vec<_>>();
    entries.sort_by(|a, b| a.name.cmp(&b.name).then(a.kind.cmp(b.kind)));
    DocModel {
        source,
        retention: section.retention,
        documented: section.coverage.documented_symbols,
        total: section.coverage.total_symbols,
        entries,
        diagnostics,
        section: section.clone(),
        package,
    }
}

fn retention_name(retention: DocumentationRetentionV1) -> &'static str {
    match retention {
        DocumentationRetentionV1::None => "none",
        DocumentationRetentionV1::Public => "public",
        DocumentationRetentionV1::All => "all",
    }
}

fn directive_line(kind: &str, name: &str, text: &str) -> String {
    let mut line = format!("@{kind}");
    if !name.is_empty() {
        let _ = write!(line, " {name}");
    }
    if !text.is_empty() {
        let _ = write!(line, " {text}");
    }
    line
}

fn render_human(model: &DocModel) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "{} ({} retention, {}/{} symbols documented)",
        model.source,
        retention_name(model.retention),
        model.documented,
        model.total
    );
    for entry in &model.entries {
        let _ = writeln!(out, "\n{} [{}]", entry.name, entry.kind);
        if let Some(summary) = &entry.summary {
            let _ = writeln!(out, "  {summary}");
        }
        for line in entry.body.lines() {
            let _ = writeln!(out, "  {line}");
        }
        for (kind, name, text) in &entry.directives {
            let _ = writeln!(out, "  {}", directive_line(kind, name, text));
        }
        for (language, source) in &entry.examples {
            let _ = writeln!(out, "  example ({language}):");
            for line in source.lines() {
                let _ = writeln!(out, "    {line}");
            }
        }
    }
    render_human_diagnostics(&mut out, &model.diagnostics);
    out
}

fn render_human_diagnostics(out: &mut String, diagnostics: &[PackageDocDiagnostic]) {
    for diagnostic in diagnostics {
        let _ = writeln!(
            out,
            "{}: {}:{}:{}: {} [{}]",
            diagnostic.severity, diagnostic.module, diagnostic.line, diagnostic.column, diagnostic.message, diagnostic.code
        );
    }
}

fn render_markdown(model: &DocModel) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# {}\n", model.source);
    let _ = writeln!(
        out,
        "Retention: `{}`. Coverage: {}/{} symbols documented.\n",
        retention_name(model.retention),
        model.documented,
        model.total
    );
    for entry in &model.entries {
        let _ = writeln!(out, "## `{}`\n\n*{}*\n", entry.name, entry.kind);
        if let Some(summary) = &entry.summary {
            let _ = writeln!(out, "{summary}\n");
        }
        if !entry.body.is_empty() {
            let _ = writeln!(out, "{}\n", entry.body);
        }
        for (kind, name, text) in &entry.directives {
            let _ = writeln!(
                out,
                "- **@{kind}**{}{}",
                if name.is_empty() { String::new() } else { format!(" `{name}`") },
                if text.is_empty() { String::new() } else { format!(" {text}") }
            );
        }
        if !entry.directives.is_empty() {
            out.push('\n');
        }
        for (language, source) in &entry.examples {
            let _ = writeln!(out, "```{language}\n{source}\n```\n");
        }
    }
    if !model.diagnostics.is_empty() {
        let _ = writeln!(out, "## Diagnostics\n");
        for diagnostic in &model.diagnostics {
            let _ = writeln!(
                out,
                "- {} `{}:{}:{}` {} (`{}`)",
                diagnostic.severity, diagnostic.module, diagnostic.line, diagnostic.column, diagnostic.message, diagnostic.code
            );
        }
    }
    out
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn render_html(model: &DocModel) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n</head>\n<body>",
        escape_html(&model.source)
    );
    let _ = writeln!(out, "<h1>{}</h1>", escape_html(&model.source));
    let _ = writeln!(
        out,
        "<p>Retention: <code>{}</code>. Coverage: {}/{} symbols documented.</p>",
        retention_name(model.retention),
        model.documented,
        model.total
    );
    for entry in &model.entries {
        let _ = writeln!(
            out,
            "<section>\n<h2><code>{}</code> <small>{}</small></h2>",
            escape_html(&entry.name),
            entry.kind
        );
        if let Some(summary) = &entry.summary {
            let _ = writeln!(out, "<p>{}</p>", escape_html(summary));
        }
        if !entry.body.is_empty() {
            let _ = writeln!(out, "<pre>{}</pre>", escape_html(&entry.body));
        }
        if !entry.directives.is_empty() {
            out.push_str("<ul>\n");
            for (kind, name, text) in &entry.directives {
                let _ = writeln!(out, "<li>{}</li>", escape_html(&directive_line(kind, name, text)));
            }
            out.push_str("</ul>\n");
        }
        for (language, source) in &entry.examples {
            let _ = writeln!(
                out,
                "<pre><code class=\"language-{}\">{}</code></pre>",
                escape_html(language),
                escape_html(source)
            );
        }
        out.push_str("</section>\n");
    }
    if !model.diagnostics.is_empty() {
        out.push_str("<h2>Diagnostics</h2>\n<ul>\n");
        for diagnostic in &model.diagnostics {
            let _ = writeln!(
                out,
                "<li>{} <code>{}:{}:{}</code> {} (<code>{}</code>)</li>",
                diagnostic.severity,
                escape_html(&diagnostic.module),
                diagnostic.line,
                diagnostic.column,
                escape_html(&diagnostic.message),
                escape_html(&diagnostic.code)
            );
        }
        out.push_str("</ul>\n");
    }
    out.push_str("</body>\n</html>\n");
    out
}

fn render_json(model: &DocModel) -> String {
    let entries = model
        .entries
        .iter()
        .map(|entry| {
            serde_json::json!({
                "name": entry.name,
                "kind": entry.kind,
                "summary": entry.summary,
                "body": entry.body,
                "directives": entry.directives.iter().map(|(kind, name, text)| serde_json::json!({ "kind": kind, "name": name, "text": text })).collect::<Vec<_>>(),
                "examples": entry.examples.iter().map(|(language, source)| serde_json::json!({ "language": language, "source": source })).collect::<Vec<_>>(),
            })
        })
        .collect::<Vec<_>>();
    let diagnostics = model
        .diagnostics
        .iter()
        .map(|d| {
            serde_json::json!({
                "module": d.module, "code": d.code, "severity": d.severity, "message": d.message, "line": d.line, "column": d.column,
            })
        })
        .collect::<Vec<_>>();
    let document = serde_json::json!({
        "source": model.source,
        "retention": retention_name(model.retention),
        "coverage": { "documented": model.documented, "total": model.total },
        "entries": entries,
        "diagnostics": diagnostics,
    });
    let mut text = serde_json::to_string_pretty(&document).expect("documentation JSON is serializable");
    text.push('\n');
    text
}

fn extension(format: DocFormat) -> &'static str {
    match format {
        DocFormat::Human => "txt",
        DocFormat::Markdown => "md",
        DocFormat::Json => "json",
        DocFormat::Html => "html",
        DocFormat::Bundle => "json",
        DocFormat::Site | DocFormat::Web => unreachable!("a site is a directory, not a single file"),
    }
}

/// Where `--output` sends the rendering: an existing directory or an
/// extension-less path names a directory that receives `documentation.<ext>`;
/// anything else is the file itself.
fn output_file(output: &Path, format: DocFormat) -> PathBuf {
    if output.is_dir() || output.extension().is_none() {
        output.join(format!("documentation.{}", extension(format)))
    } else {
        output.to_path_buf()
    }
}

fn emit(rendered: &str, output: Option<&Path>, format: DocFormat) -> Result<(), CliError> {
    match output {
        None => {
            print!("{rendered}");
            Ok(())
        }
        Some(output) => {
            let file = output_file(output, format);
            if let Some(parent) = file.parent().filter(|parent| !parent.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent).map_err(|error| CliError::io(format!("{}: {error}", parent.display())))?;
            }
            std::fs::write(&file, rendered).map_err(|error| CliError::io(format!("{}: {error}", file.display())))?;
            println!("wrote {}", file.display());
            Ok(())
        }
    }
}

/// `telos doc`.
pub fn doc(args: &DocArgs) -> Result<(), CliError> {
    if let DocSource::CheckSite { dir } = &args.source {
        let problems = crate::site_writer::check(dir)?;
        for problem in &problems {
            eprintln!("{problem}");
        }
        return if problems.is_empty() {
            Ok(())
        } else {
            Err(CliError::documentation(format!("{} site problem(s)", problems.len())))
        };
    }
    let limits = ValidationLimits::default();
    let model = match &args.source {
        DocSource::Artifact { artifact } => {
            let bytes = std::fs::read(artifact).map_err(|error| CliError::io(format!("{}: {error}", artifact.display())))?;
            let section = load_artifact_presentation(&bytes, ArtifactPresentationPolicy::Documentation, &limits)?.ok_or_else(|| {
                CliError::artifact(format!(
                    "{} retains no documentation (compile with --documentation public or all)",
                    artifact.display()
                ))
            })?;
            let package = artifact_package_label(&bytes, &limits)?;
            model_of(artifact.display().to_string(), package, &section, Vec::new())
        }
        DocSource::Source(input) => {
            let documentation = prepare_documentation(input.as_ref())?;
            let package = PackageLabel {
                name: input.name.clone(),
                version: input.version.clone(),
            };
            model_of(
                format!("{} {}", input.name, input.version),
                package,
                &documentation.section,
                documentation.diagnostics,
            )
        }
        DocSource::CheckSite { .. } => unreachable!("handled above"),
    };

    if args.check {
        // The check reports problems and nothing else; the rendering is only
        // produced when asked for with `--output`.
        let mut report = String::new();
        render_human_diagnostics(&mut report, &model.diagnostics);
        eprint!("{report}");
        if args.output.is_some() {
            deliver(&model, args)?;
        }
        if !model.diagnostics.is_empty() {
            return Err(CliError::documentation(format!("{} documentation diagnostic(s)", model.diagnostics.len())));
        }
        return Ok(());
    }
    deliver(&model, args)
}

/// Writes the rendering the arguments ask for: a single document, or a site directory.
fn deliver(model: &DocModel, args: &DocArgs) -> Result<(), CliError> {
    if matches!(args.format, DocFormat::Bundle | DocFormat::Web) {
        return deliver_bundle(model, args);
    }
    if args.format != DocFormat::Site {
        return emit(&render(model, args.format), args.output.as_deref(), args.format);
    }
    let Some(output) = args.output.as_deref() else {
        return Err(CliError::usage("`--format site` writes a directory: name it with `--output DIR`"));
    };
    let diagnostics = model
        .diagnostics
        .iter()
        .map(|d| CompilerDiagnostic {
            module: d.module.clone(),
            line: d.line,
            column: d.column,
            code: d.code.clone(),
            severity: d.severity.clone(),
            message: d.message.clone(),
        })
        .collect::<Vec<_>>();
    let input = SiteInput {
        package: model.package.clone(),
        section: &model.section,
        diagnostics: &diagnostics,
        limits: SiteLimits::default(),
    };
    let loaded = args
        .with_artifact
        .iter()
        .map(|spec| crate::input::load_doc_dependency(spec))
        .collect::<Result<Vec<_>, _>>()?;
    let dependencies = loaded
        .iter()
        .map(|dependency| telos_doc_site::Dependency {
            package: PackageLabel {
                name: dependency.name.clone(),
                version: dependency.version.clone(),
            },
            namespace: dependency.namespace.clone(),
            section: dependency.section.as_ref(),
        })
        .collect::<Vec<_>>();
    let site =
        telos_doc_site::generate_composed(&input, &dependencies).map_err(|error| CliError::documentation(format!("cannot generate the site: {error}")))?;
    for diagnostic in &site.diagnostics {
        eprintln!("warning: {} [{}] {}", diagnostic.owner, diagnostic.code, diagnostic.message);
    }
    let report = crate::site_writer::write(output, &site)?;
    eprintln!("site: {} written, {} unchanged, {} removed", report.written, report.unchanged, report.removed);
    println!("wrote {} files to {}", report.total(), output.display());
    Ok(())
}

/// Projects the `ApiDocBundle`, and for `--format web` builds the React site from it.
fn deliver_bundle(model: &DocModel, args: &DocArgs) -> Result<(), CliError> {
    let input = SiteInput {
        package: model.package.clone(),
        section: &model.section,
        diagnostics: &[],
        limits: SiteLimits::default(),
    };
    let bundle = telos_doc_site::generate_bundle(&input).map_err(|error| CliError::documentation(format!("cannot project the bundle: {error}")))?;
    if bundle.omitted_implementations > 0 {
        eprintln!(
            "warning: {} documented implementation callable(s) are not part of bundle schema 2",
            bundle.omitted_implementations
        );
    }
    if args.format == DocFormat::Web {
        let Some(output) = args.output.as_deref() else {
            return Err(CliError::usage("`--format web` writes a directory: name it with `--output DIR`"));
        };
        let written = crate::web_build::build(&args.web_app, output, &model.package, &bundle.json)?;
        println!("wrote {written} files to {}", output.display());
        return Ok(());
    }
    match args.output.as_deref() {
        None => emit(&bundle.json, None, DocFormat::Bundle),
        Some(output) => {
            let file = if output.is_dir() || output.extension().is_none() {
                output.join("api-docs.json")
            } else {
                output.to_path_buf()
            };
            if let Some(parent) = file.parent().filter(|parent| !parent.as_os_str().is_empty()) {
                std::fs::create_dir_all(parent).map_err(|error| CliError::io(format!("{}: {error}", parent.display())))?;
            }
            std::fs::write(&file, &bundle.json).map_err(|error| CliError::io(format!("{}: {error}", file.display())))?;
            println!("wrote {}", file.display());
            Ok(())
        }
    }
}

/// Name and version recorded in an artifact's header, so a site is titled the same from artifact as from source.
fn artifact_package_label(bytes: &[u8], limits: &ValidationLimits) -> Result<PackageLabel, CliError> {
    let view = TeloscContainerView::parse(bytes, limits).map_err(|error| CliError::artifact(error.to_string()))?;
    Ok(match &view.header().package_identity {
        TeloscPackageIdentity::Package { package, version } => PackageLabel {
            name: package.to_string(),
            version: version.to_string(),
        },
        TeloscPackageIdentity::Builtin { namespace, version } => PackageLabel {
            name: namespace.to_string(),
            version: version.to_string(),
        },
    })
}

fn render(model: &DocModel, format: DocFormat) -> String {
    match format {
        DocFormat::Human => render_human(model),
        DocFormat::Markdown => render_markdown(model),
        DocFormat::Json => render_json(model),
        DocFormat::Html => render_html(model),
        DocFormat::Site | DocFormat::Web | DocFormat::Bundle => unreachable!("generated by `deliver`, not rendered to a string"),
    }
}
