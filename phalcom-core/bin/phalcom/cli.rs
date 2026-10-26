use crate::disasm;
use anyhow::{Context, Result, bail};
use clap::{Args, Parser, Subcommand, ValueHint};
use phalcom_core::compiler::attributes::CompileMode;
use phalcom_core::diagnostics::style::{ColorMode, RenderConfig};
use phalcom_core::vm::VM;
use std::sync::Arc;
use std::{fs, path::PathBuf};

fn trace_semantic_bootstrap(message: &str) {
    if std::env::var_os("PHALCOM_TRACE_SEMANTIC_BOOTSTRAP").is_some() {
        eprintln!("[semantic bootstrap trace] {message}");
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum)]
pub enum DiagnosticDetailArg {
    Compact,
    Explain,
    Trace,
}

impl From<DiagnosticDetailArg> for phalcom_semantic::DiagnosticDetail {
    fn from(value: DiagnosticDetailArg) -> Self {
        match value {
            DiagnosticDetailArg::Compact => Self::Compact,
            DiagnosticDetailArg::Explain => Self::Explain,
            DiagnosticDetailArg::Trace => Self::Trace,
        }
    }
}

/// Run, tokenize, parse, or disassemble phalcom source.
#[derive(Parser)]
#[command(author, about, long_about = None)]
pub struct Cli {
    /// Path to a `.ph` file
    #[arg(value_name = "path", value_hint = ValueHint::FilePath, conflicts_with = "source")]
    pub(crate) path: Option<PathBuf>,

    /// Provide source inline instead of a file
    #[arg(short = 'i', long, value_name = "source", conflicts_with = "path")]
    pub(crate) source: Option<String>,

    /// Compile contracts (`@requires`/`@ensures`/`@invariant`) in release mode
    /// (U-ANNOT-CONTRACTS plan §3.6): `@requires`'s guard stays woven,
    /// `@ensures`/`@invariant`'s guards are stripped (no-op weave), and
    /// reflectable contract metadata (`MethodObject::contracts`) is retained
    /// by default — pass `--strip-contract-metadata` alongside this flag to
    /// also strip it. Conflicts with `--unchecked`. Only affects the default
    /// (no-subcommand) run path.
    #[arg(long, conflicts_with = "unchecked")]
    pub(crate) release: bool,

    /// Compile contracts in unchecked mode (plan §3.6): every
    /// `@requires`/`@ensures`/`@invariant` guard is stripped (no-op weave)
    /// and reflectable contract metadata is stripped by default. Conflicts
    /// with `--release`. Only affects the default (no-subcommand) run path.
    #[arg(long, conflicts_with = "release")]
    pub(crate) unchecked: bool,

    /// Forces reflectable contract metadata (`MethodObject::contracts`) to be
    /// stripped even under `--release`, where it is otherwise retained by
    /// default (plan §3.6). Has no additional effect under `--unchecked`
    /// (metadata there is already stripped by default) or under the default
    /// debug mode (metadata is always retained in debug).
    #[arg(long)]
    pub(crate) strip_contract_metadata: bool,

    /// Colorize diagnostic output: `auto` (the default — color iff stderr is a TTY and
    /// `NO_COLOR` is unset), `always`, or `never` (traceback spec IS §3.2, PDR-0014).
    #[arg(long, value_enum, default_value_t = ColorMode::Auto)]
    pub(crate) color: ColorMode,

    /// ASCII-only diagnostic rendering: forces the ASCII glyph set and, unless
    /// `--color=always` is also given, disables color too (IS §3.3 — the two axes stay
    /// separable, so `--color=always --plain` yields ASCII glyphs *with* color).
    #[arg(long)]
    pub(crate) plain: bool,

    /// Semantic diagnostic detail: compact, explain (default), or trace.
    #[arg(long, value_enum, default_value_t = DiagnosticDetailArg::Explain, global = true)]
    pub(crate) diagnostic_detail: DiagnosticDetailArg,

    /// Show core library frames in tracebacks
    #[arg(long)]
    pub(crate) trace_core: bool,

    /// Trace format: `text` or `json`
    #[arg(long, default_value = "text")]
    pub(crate) trace_format: String,

    /// Comma-separated list of trace targets (e.g. `fibers`, `dispatch`)
    #[arg(long, value_delimiter = ',', default_value = "")]
    pub(crate) trace: Vec<String>,

    /// Sub-command to execute
    #[command(subcommand)]
    pub(crate) command: Option<Commands>,
}

impl Cli {
    /// Resolves the `--release`/`--unchecked` flags (mutually exclusive via
    /// `clap`'s `conflicts_with`, so at most one is set) into a
    /// [`CompileMode`], defaulting to [`CompileMode::Debug`] when neither is
    /// passed (U-ANNOT-CONTRACTS plan §3.6).
    pub(crate) fn compile_mode(&self) -> CompileMode {
        if self.unchecked {
            CompileMode::Unchecked
        } else if self.release {
            CompileMode::Release
        } else {
            CompileMode::Debug
        }
    }

    /// Resolves `--color`/`--plain` (plus the real process environment — `NO_COLOR`, whether
    /// stderr is a TTY) into a [`RenderConfig`] (IS §3.2, §3.3).
    pub(crate) fn render_config(&self) -> RenderConfig {
        RenderConfig::from_env(self.color, self.plain)
    }
}

#[derive(Subcommand)]
pub enum Commands {
    /// Tokenize phalcom source and print tokens
    Tokenize(TokenizeArgs),

    /// Parse phalcom source and print the AST
    Parse(ParseArgs),

    /// Print disassembled phalcom bytecode
    Disasm(DisasmArgs),

    /// Lex and parse phalcom source, reporting syntax diagnostics without compiling or running
    Check(CheckArgs),

    /// Print version
    Version,

    /// Build or run precompiled `.telosc` artifacts
    #[command(subcommand)]
    Artifact(ArtifactCommand),
}

/// Artifact pipeline: `universe.telosc` once, package artifacts over it, then
/// source-free execution of a package on a VM bootstrapped from Universe.
#[derive(Subcommand)]
pub enum ArtifactCommand {
    /// Compile the canonical Universe into a full compiler + executable artifact
    Universe {
        /// Optional path to `.telos` state directory
        #[arg(long, value_name = "dir")]
        state: Option<PathBuf>,
        /// Output path for `universe.telosc`
        #[arg(short, long, value_name = "path")]
        output: PathBuf,
        /// Force a cold build
        #[arg(long)]
        fresh: bool,
        /// Explain build disposition
        #[arg(long)]
        explain: bool,
    },
    /// Compile a package project into a full compiler + executable artifact
    Package {
        /// Package project directory (containing `Archon.toml`)
        #[arg(value_name = "project")]
        project: PathBuf,
        /// Precompiled Universe artifact to compile against
        #[arg(long, value_name = "path")]
        universe: PathBuf,
        /// Precompiled dependency package artifacts; a `Archon.toml`
        /// dependency binds to the artifact of the same package name
        #[arg(long = "dep", value_name = "path")]
        dependencies: Vec<PathBuf>,
        /// Output path for the package `.telosc`
        #[arg(short, long, value_name = "path")]
        output: PathBuf,
    },
    /// Load a package artifact over Universe and run its initializers
    Run {
        /// Package `.telosc`
        #[arg(value_name = "package")]
        package: PathBuf,
        /// Precompiled Universe artifact providing the VM
        #[arg(long, value_name = "path")]
        universe: PathBuf,
        /// Dependency package artifacts the package was compiled against,
        /// installed before it in dependency order
        #[arg(long = "dep", value_name = "path")]
        dependencies: Vec<PathBuf>,
    },
}

/// Executes one [`ArtifactCommand`].
pub fn cmd_artifact(command: ArtifactCommand) -> Result<()> {
    use phalcom_compiler_artifact::limits::ValidationLimits;
    use phalcom_core::modules::canonical_artifact::load_universe_telosc;
    use phalcom_core::modules::{build_full_package_telosc, load_package_telosc, write_full_package_telosc};

    let limits = ValidationLimits::default();
    match command {
        ArtifactCommand::Universe { state, output, fresh, explain } => {
            let state_dir = state
                .or_else(phalcom_core::modules::universe_artifact_store::configured_universe_state_dir)
                .unwrap_or_else(phalcom_core::modules::universe_artifact_store::configured_universe_state_path);
            let report = phalcom_core::modules::universe_artifact_store::build_universe_artifact(&state_dir, &output, fresh, explain)
                .map_err(|error| anyhow::anyhow!("{error}"))?;
            eprintln!("universe: {:?} (generation {})", report.disposition, report.generation);
        }
        ArtifactCommand::Package {
            project,
            universe,
            dependencies,
            output,
        } => {
            let loaded = load_universe_telosc(&universe, &limits).map_err(|error| anyhow::anyhow!("{error}"))?;
            let dependencies = dependencies.iter().map(std::fs::read).collect::<Result<Vec<_>, _>>()?;
            let built = build_full_package_telosc(&project, &loaded, &dependencies, &limits).map_err(|error| anyhow::anyhow!("{error}"))?;
            write_full_package_telosc(&output, &loaded, &dependencies, &built).map_err(|error| anyhow::anyhow!("{error}"))?;
            eprintln!("wrote {} ({} bytes)", output.display(), built.bytes.len());
        }
        ArtifactCommand::Run {
            package,
            universe,
            dependencies,
        } => {
            let loaded = load_universe_telosc(&universe, &limits).map_err(|error| anyhow::anyhow!("{error}"))?;
            let package = load_package_telosc(&package, &loaded, &dependencies, &limits).map_err(|error| anyhow::anyhow!("{error}"))?;
            let mut vm = loaded.new_vm().map_err(|error| anyhow::anyhow!("{error}"))?;
            package.install_into(&mut vm).map_err(|error| anyhow::anyhow!("{error}"))?;
        }
    }
    Ok(())
}

/// Tokenize phalcom code
#[derive(Args)]
pub struct TokenizeArgs {
    /// Path to a `.ph` file
    #[arg(value_name = "path", value_hint = clap::ValueHint::FilePath, conflicts_with = "source")]
    path: Option<PathBuf>,

    /// Provide source inline instead of a file
    #[arg(short, long, value_name = "source", conflicts_with = "path")]
    source: Option<String>,
}

/// Parse phalcom code
#[derive(Args)]
pub struct ParseArgs {
    /// Path to a `.ph` file
    #[arg(value_name = "path", value_hint = clap::ValueHint::FilePath, conflicts_with = "source")]
    path: Option<PathBuf>,

    /// Provide source inline instead of a file
    #[arg(short, long, value_name = "source", conflicts_with = "path")]
    source: Option<String>,
}

/// Lex and parse phalcom code, reporting syntax diagnostics only
#[derive(Args)]
pub struct CheckArgs {
    /// Path to a `.ph` file
    #[arg(value_name = "path", value_hint = clap::ValueHint::FilePath, conflicts_with = "source")]
    path: Option<PathBuf>,

    /// Provide source inline instead of a file
    #[arg(short, long, value_name = "source", conflicts_with = "path")]
    source: Option<String>,

    /// Output format: `text` (human-readable, default) or `json` (machine-readable, one diagnostic per syntax error)
    #[arg(long, value_name = "format", default_value = "text")]
    format: String,
}

/// Disassemble phalcom code
#[derive(Args)]
pub struct DisasmArgs {
    /// Path to a `.ph` file
    #[arg(value_name = "path", value_hint = ValueHint::FilePath, conflicts_with = "source")]
    path: Option<PathBuf>,

    /// Provide source inline instead of a file
    #[arg(short, long, value_name = "source", conflicts_with = "path")]
    source: Option<String>,
}

pub fn cmd_run(cli: Cli) -> Result<()> {
    if let Some(p) = &cli.path {
        if !p.exists() {
            eprintln!("Error: File {} does not exist", p.display());
            std::process::exit(66);
        }
    }
    let compile_mode = cli.compile_mode();
    let strip_contract_metadata = cli.strip_contract_metadata;

    let selection = if let Some(src) = &cli.source {
        phalcom_core::modules::compile::EntrySelection::Inline(src.as_str().into())
    } else if let Some(path) = &cli.path {
        let canonical = fs::canonicalize(path).with_context(|| format!("Failed to resolve path {}", path.display()))?;
        if canonical.is_dir() {
            if phalcom_modules::locate_project(&canonical).is_ok() {
                phalcom_core::modules::compile::EntrySelection::Project(canonical)
            } else if canonical.join("package.ph").is_file() {
                phalcom_core::modules::compile::EntrySelection::Package(canonical)
            } else {
                bail!(
                    "directory '{}' is neither a Project (Archon.toml or a declared development world) nor a Package (package.ph)",
                    canonical.display()
                );
            }
        } else {
            phalcom_core::modules::compile::EntrySelection::Module(canonical)
        }
    } else {
        let source = match read_source(cli.path.clone(), cli.source.clone()) {
            Ok(s) => s,
            Err(err) => {
                eprintln!("Error: {}", err);
                std::process::exit(74);
            }
        };
        phalcom_core::modules::compile::EntrySelection::Inline(source.as_str().into())
    };

    if cli.trace.iter().any(|t| t == "dispatch") && !cfg!(feature = "vm-trace") {
        eprintln!("warning: --trace=dispatch requested but the 'vm-trace' cargo feature is not enabled");
    }

    let program = match phalcom_core::modules::compile::ProgramCompiler::compile_entry_selection_with_mode(selection, compile_mode) {
        Ok(program) => program,
        Err(err) => {
            // Structured diagnostics are formatted here, at the user-facing boundary; never reparse formatted errors.
            if let phalcom_core::modules::compile::ProgramCompileError::ModuleLoad(phalcom_modules::ModuleLoadError::Parse { source, error, .. }) = &err {
                let source_text = fs::read_to_string(source).unwrap_or_default();
                let path = source.display().to_string();
                print_syntax_error(error, &source_text, Some(&path), false, &cli.render_config());
                std::process::exit(65);
            }
            if let phalcom_core::modules::compile::ProgramCompileError::Parse(parse_err) = &err {
                let source_text = cli
                    .source
                    .clone()
                    .or_else(|| cli.path.as_ref().and_then(|path| fs::read_to_string(path).ok()))
                    .unwrap_or_default();
                let path = cli
                    .path
                    .as_ref()
                    .and_then(|path| fs::canonicalize(path).ok())
                    .map(|path| path.display().to_string());
                print_syntax_error(parse_err, &source_text, path.as_deref(), false, &cli.render_config());
                std::process::exit(65);
            }
            if let phalcom_core::modules::compile::ProgramCompileError::Semantic(diags) = &err {
                if let Some(snapshot) = diags.snapshot.as_deref() {
                    let detail: phalcom_semantic::DiagnosticDetail = cli.diagnostic_detail.into();
                    let config = cli.render_config();
                    for (_, module_diags) in diags.iter() {
                        for diag in module_diags {
                            print_rich_semantic_text(diag, snapshot, snapshot.sources().as_ref(), detail, &config);
                        }
                    }
                } else {
                    for (_, module_diags) in diags.iter() {
                        for diag in module_diags {
                            let sources = std::collections::BTreeMap::new();
                            print_semantic_fallback_text(diag, &sources, &cli.render_config());
                        }
                    }
                }
                std::process::exit(65);
            }
            eprintln!("Compile error: {err}");
            std::process::exit(65);
        }
    };

    trace_semantic_bootstrap("program compilation complete");
    let mut vm = VM::new();
    trace_semantic_bootstrap("VM construction complete");
    vm.compile_mode = compile_mode;
    vm.strip_contract_metadata = strip_contract_metadata;
    vm.trace_core = cli.trace_core;
    vm.trace_format_json = cli.trace_format == "json";
    vm.trace_fibers = cli.trace.iter().any(|t| t == "fibers");
    trace_semantic_bootstrap("VM execution started");
    let run_res = vm.run_compiled(&program);
    trace_semantic_bootstrap("VM execution returned");

    let leaks = vm.resources.leaks();
    if !leaks.is_empty() {
        for (kind, site) in &leaks {
            let site_str = site.map(|s| format!("{}:{}", s.start, s.end)).unwrap_or_else(|| "unknown".to_string());
            eprintln!("Unclosed resource kind: {} opened at {}", kind, site_str);
            if kind.to_string() == "BufferedWriter" {
                eprintln!("Note: pending bytes may be lost for unclosed BufferedWriter");
            }
        }
        if vm.strict_resources {
            std::process::exit(70);
        }
    }

    if let Err(err) = run_res {
        // A materialization compiler error does not retain its module identity.
        // Use source only when the compiled program has one unambiguous module.
        let source_module = if program.modules.len() == 1 { program.modules.values().next() } else { None };
        let source_path = source_module
            .and_then(|module| module.source.as_ref())
            .map(|source| source.display_path.display().to_string());
        let source_text = source_module.and_then(|module| module.source_text.as_deref());
        match err {
            phalcom_core::error::PhError::Compile(error) => {
                let source = source_text.map(|text| phalcom_core::diagnostics::compiler::DiagnosticSource {
                    path: source_path.as_deref(),
                    text,
                });
                eprint!(
                    "{}",
                    phalcom_core::diagnostics::compiler::render_compiler_diagnostic(&error, source, &cli.render_config())
                );
                std::process::exit(65);
            }
            phalcom_core::error::PhError::Parse(error) => {
                let source = source_text.map(|text| phalcom_core::diagnostics::syntax::SyntaxDiagnosticSource {
                    path: source_path.as_deref(),
                    text,
                });
                eprint!(
                    "{}",
                    phalcom_core::diagnostics::syntax::render_syntax_diagnostic(&error, source, &cli.render_config())
                );
                std::process::exit(65);
            }
            phalcom_core::error::PhError::Runtime(_) | phalcom_core::error::PhError::ModuleInitialization(_) => {
                std::process::exit(70);
            }
            phalcom_core::error::PhError::Io(_) => {
                std::process::exit(74);
            }
            _ => {
                std::process::exit(1);
            }
        }
    }
    Ok(())
}

pub fn cmd_tokenize(args: TokenizeArgs) -> Result<()> {
    let source = read_source(args.path, args.source)?;
    let lexer = phalcom_ast::lexer::Lexer::new(&source);
    for token in lexer {
        let token = token.unwrap();
        println!("{token:?}");
    }
    Ok(())
}

pub fn cmd_parse(args: ParseArgs) -> Result<()> {
    let source = read_source(args.path, args.source)?;
    let program = phalcom_ast::parse_source(&source, 0)?;
    println!("{program:#?}");
    Ok(())
}

fn print_rich_semantic_json(
    diag: &phalcom_semantic::SemanticDiagnostic,
    snapshot: &phalcom_semantic::SemanticSnapshot,
    sources: &std::collections::BTreeMap<phalcom_modules::identity::ModuleId, Arc<phalcom_modules::source::ParsedModuleUnit>>,
    detail: phalcom_semantic::DiagnosticDetail,
) {
    let sources = phalcom_core::diagnostics::semantic::SemanticDiagnosticSources::new(sources);
    println!(
        "{}",
        phalcom_core::diagnostics::semantic::semantic_diagnostic_json(diag, snapshot, &sources, detail)
    );
}

fn print_rich_semantic_text(
    diag: &phalcom_semantic::SemanticDiagnostic,
    snapshot: &phalcom_semantic::SemanticSnapshot,
    sources: &std::collections::BTreeMap<phalcom_modules::identity::ModuleId, Arc<phalcom_modules::source::ParsedModuleUnit>>,
    detail: phalcom_semantic::DiagnosticDetail,
    config: &RenderConfig,
) {
    let sources = phalcom_core::diagnostics::semantic::SemanticDiagnosticSources::new(sources);
    eprint!(
        "{}",
        phalcom_core::diagnostics::semantic::render_semantic_diagnostic(diag, snapshot, &sources, detail, config)
    );
}

fn print_semantic_fallback_json(
    diag: &phalcom_semantic::SemanticDiagnostic,
    sources: &std::collections::BTreeMap<phalcom_modules::identity::ModuleId, Arc<phalcom_modules::source::ParsedModuleUnit>>,
) {
    let sources = phalcom_core::diagnostics::semantic::SemanticDiagnosticSources::new(sources);
    println!("{}", phalcom_core::diagnostics::semantic::semantic_diagnostic_fallback_json(diag, &sources));
}

fn print_semantic_fallback_text(
    diag: &phalcom_semantic::SemanticDiagnostic,
    sources: &std::collections::BTreeMap<phalcom_modules::identity::ModuleId, Arc<phalcom_modules::source::ParsedModuleUnit>>,
    config: &RenderConfig,
) {
    let sources = phalcom_core::diagnostics::semantic::SemanticDiagnosticSources::new(sources);
    eprint!("{}", phalcom_core::diagnostics::semantic::render_semantic_fallback(diag, &sources, config));
}

/// Lexes and parses source only (no compile, no run) and reports syntax
/// diagnostics.
///
/// Exits `0` with no output on a clean parse; exits `65` and prints exactly one
/// diagnostic otherwise (the front end currently stops at the first syntax
/// error). `--format json` emits a single-line, machine-readable object
/// intended for editor tooling (e.g. an LSP-less VS Code extension shelling
/// out per save); `--format text` (default) reuses the existing span-aware
/// renderer.
pub fn cmd_check(args: CheckArgs, detail: DiagnosticDetailArg, render_config: RenderConfig) -> Result<()> {
    let selection = if let Some(p) = args.path.clone() {
        if !p.exists() {
            eprintln!("Error: File {} does not exist", p.display());
            std::process::exit(66);
        }
        if p.is_dir() {
            if phalcom_modules::locate_project(&p).is_ok() {
                phalcom_core::modules::compile::EntrySelection::Project(p)
            } else {
                phalcom_core::modules::compile::EntrySelection::Package(p)
            }
        } else {
            phalcom_core::modules::compile::EntrySelection::Module(p)
        }
    } else if let Some(source) = args.source.clone() {
        phalcom_core::modules::compile::EntrySelection::Inline(Arc::from(source))
    } else {
        eprintln!("Error: Either a path or inline source must be provided to check");
        std::process::exit(64);
    };

    match phalcom_core::modules::compile::ProgramAnalyzer::analyze_entry_selection(selection) {
        Ok(analyzed) => {
            if analyzed.semantic.has_errors() {
                for diag in analyzed.semantic.all_diagnostics() {
                    if args.format == "json" {
                        print_rich_semantic_json(diag, &analyzed.semantic, &analyzed.sources, detail.into());
                    } else {
                        print_rich_semantic_text(diag, &analyzed.semantic, &analyzed.sources, detail.into(), &render_config);
                    }
                }
                std::process::exit(65);
            }
            Ok(())
        }
        Err(err) => match err {
            phalcom_core::modules::compile::ProgramCompileError::Semantic(diags) => {
                let sources = std::collections::BTreeMap::new();
                for (_, module_diags) in diags.iter() {
                    for diag in module_diags {
                        if args.format == "json" {
                            print_semantic_fallback_json(diag, &sources);
                        } else {
                            print_semantic_fallback_text(diag, &sources, &render_config);
                        }
                    }
                }
                std::process::exit(65);
            }
            phalcom_core::modules::compile::ProgramCompileError::ModuleLoad(phalcom_modules::ModuleLoadError::Parse { source, error, .. }) => {
                let source_text = fs::read_to_string(&source).unwrap_or_default();
                let path_display = source.display().to_string();
                if args.format == "json" {
                    print_syntax_error(&error, &source_text, Some(&path_display), true, &render_config);
                } else {
                    print_syntax_error(&error, &source_text, Some(&path_display), false, &render_config);
                }
                std::process::exit(65);
            }
            phalcom_core::modules::compile::ProgramCompileError::Parse(parse_err) => {
                let source_text = if let Some(ref p) = args.path {
                    fs::read_to_string(p).unwrap_or_default()
                } else {
                    args.source.clone().unwrap_or_default()
                };
                let path_display = args
                    .path
                    .as_ref()
                    .and_then(|p| fs::canonicalize(p).ok())
                    .map(|p| p.display().to_string())
                    .or_else(|| args.path.as_ref().map(|p| p.display().to_string()));
                if args.format == "json" {
                    print_syntax_error(&parse_err, &source_text, path_display.as_deref(), true, &render_config);
                } else {
                    print_syntax_error(&parse_err, &source_text, path_display.as_deref(), false, &render_config);
                }
                std::process::exit(65);
            }
            _ => {
                eprintln!("Check error: {err}");
                std::process::exit(65);
            }
        },
    }
}

fn print_syntax_error(error: &phalcom_ast::error::SyntaxError, source: &str, path: Option<&str>, json: bool, config: &RenderConfig) {
    if json {
        println!("{}", phalcom_core::diagnostics::syntax::syntax_diagnostic_json(error, Some(source), path));
    } else {
        let source = phalcom_core::diagnostics::syntax::SyntaxDiagnosticSource { path, text: source };
        eprint!("{}", phalcom_core::diagnostics::syntax::render_syntax_diagnostic(error, Some(source), config));
    }
}

pub fn cmd_disasm(args: DisasmArgs) -> Result<()> {
    let source = read_source(args.path, args.source)?;
    disasm::disassemble_source(&source)?;
    Ok(())
}

pub fn cmd_version() -> Result<()> {
    let mode = phalcom_modules::builtin::universe_source_mode();
    println!("Phalcom {} (universe: {mode})", env!("CARGO_PKG_VERSION"));
    Ok(())
}

/// Reads source either from a path or an inline string. Enforces that exactly
/// one of the two options is provided.
fn read_source(path: Option<PathBuf>, source: Option<String>) -> Result<String> {
    match (path, source) {
        (Some(p), None) => fs::read_to_string(&p).with_context(|| format!("Failed to read file {}", p.display())),
        (None, Some(s)) => Ok(s),
        _ => bail!("Must provide either a path or --source/-s"),
    }
}
