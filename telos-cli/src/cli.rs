//! Argument model of the `telos` command line.

use clap::{ArgAction, Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
use telos_core::diagnostics::style::ColorMode;
use telos_semantic::DiagnosticDetail;

pub(crate) fn version_report(verbose: bool) -> Result<String, String> {
    let build = telos_toolchain_info::BuildMetadata {
        built_at: env!("TELOS_BUILD_TIMESTAMP").into(),
        source_revision: env!("TELOS_SOURCE_REVISION").into(),
        host: env!("TELOS_BUILD_HOST").into(),
    };
    let generation = if verbose {
        std::env::current_exe()
            .ok()
            .map(|path| telos_toolchain_info::discover_generation_for_executable(&path))
            .transpose()
            .map_err(|error| error.to_string())?
            .flatten()
    } else {
        None
    };
    Ok(telos_toolchain_info::render_version_report(
        "telos",
        env!("CARGO_PKG_VERSION"),
        &telos_modules::builtin::universe_source_mode().to_string(),
        &build,
        generation.as_ref(),
        verbose,
    ))
}

/// `telos`: compile an already-resolved package world.
#[derive(Debug, Parser)]
#[command(name = "telos", disable_version_flag = true, about)]
pub struct Cli {
    /// Show version and build information.
    #[arg(short = 'V', long, action = ArgAction::SetTrue)]
    pub version: bool,
    /// Include toolchain generation provenance with `--version`.
    #[arg(long, requires = "version")]
    pub verbose: bool,
    /// Resolve diagnostic color automatically, always, or never.
    #[arg(long, value_enum, default_value_t = ColorMode::Auto, global = true)]
    pub color: ColorMode,
    /// Use ASCII-only source borders and disable color unless `--color=always` is set.
    #[arg(long, global = true)]
    pub plain: bool,
    /// Amount of semantic evidence to include.
    #[arg(long, value_enum, default_value_t = DiagnosticDetailArg::Explain, global = true)]
    pub diagnostic_detail: DiagnosticDetailArg,
    /// Emit terminal text or newline-delimited JSON diagnostics.
    #[arg(long, value_enum, default_value_t = DiagnosticFormatArg::Text, global = true)]
    pub diagnostic_format: DiagnosticFormatArg,
    /// The operation to perform.
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum DiagnosticDetailArg {
    Compact,
    #[default]
    Explain,
    Trace,
}

impl From<DiagnosticDetailArg> for DiagnosticDetail {
    fn from(value: DiagnosticDetailArg) -> Self {
        match value {
            DiagnosticDetailArg::Compact => Self::Compact,
            DiagnosticDetailArg::Explain => Self::Explain,
            DiagnosticDetailArg::Trace => Self::Trace,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum DiagnosticFormatArg {
    #[default]
    Text,
    Json,
}

/// The driver's commands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Manage the canonical Universe artifact.
    Universe(UniverseArgs),
    /// Compile a package from explicit resolved inputs and freeze its `.telosc`.
    Compile(CompileArgs),
    /// Semantically check a package from explicit resolved inputs.
    Check(InputArgs),
    /// Run a package artifact's portable executable.
    Run(RunArgs),
    /// Start the interactive REPL.
    Repl,
    /// Describe a `.telosc` artifact.
    Inspect(InspectArgs),
    /// Source-free CLI tooling (completions, docs, compatibility diff) over `CLI_SCHEMA`.
    Cli(CliToolArgs),
    /// Validate a `.telosc` artifact without modifying anything.
    Verify(VerifyArgs),
    /// Render or check the documentation of an artifact or of package sources.
    Doc(DocArgs),
    /// Unstable developer commands that compile the Universe from source and
    /// run, check, or inspect loose source.
    Dev(crate::dev::DevArgs),
}

/// The explicit resolved world of a package to compile or check.
///
/// `telos` never resolves any of this itself: package versions, dependency
/// artifacts, and the Universe are named here exactly.
#[derive(Debug, Args)]
pub struct InputArgs {
    /// Directory holding the package's `.telos` and module tree.
    #[arg(long, value_name = "DIR")]
    pub package_root: PathBuf,
    /// Exact package name.
    #[arg(long)]
    pub name: String,
    /// Exact package version.
    #[arg(long)]
    pub version: String,
    /// Module namespace of the package; generated from the name (normalized to an identifier) when omitted.
    #[arg(long)]
    pub namespace: Option<String>,
    /// Entry module relative to the package, dot-separated (for example `main`).
    #[arg(long, value_name = "MODULE")]
    pub entry: String,
    /// The Universe artifact to compile over.
    #[arg(long, value_name = "FILE")]
    pub universe: PathBuf,
    /// Digest the Universe artifact must have (hex). Defaults to the named file's own.
    #[arg(long, value_name = "HEX")]
    pub universe_digest: Option<String>,
    /// A direct dependency artifact, `NAME@VERSION=FILE[#DIGEST]`, imported under
    /// its namespace as the alias.
    #[arg(long, value_name = "SPEC")]
    pub dependency: Vec<String>,
    /// A transitive dependency artifact, `NAME@VERSION=FILE[#DIGEST]`, admitted
    /// but not importable by the package; reach it with `--edge`.
    #[arg(long, value_name = "SPEC")]
    pub transitive: Vec<String>,
    /// An edge between two named artifacts, `PARENT:CHILD`.
    #[arg(long, value_name = "PARENT:CHILD")]
    pub edge: Vec<String>,
}

/// Which product `telos compile` emits.
#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum Emit {
    /// The package's full `.telosc` artifact.
    Artifact,
}

/// How much documentation a compiled artifact retains.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum Documentation {
    /// Retain none; the artifact has no `PRESENTATION` section.
    None,
    /// Retain documentation of exported declarations and their members.
    #[default]
    Public,
    /// Retain documentation of every documented declaration.
    All,
}

/// Arguments of `telos compile`.
#[derive(Debug, Args)]
pub struct CompileArgs {
    /// The resolved world to compile.
    #[command(flatten)]
    pub input: InputArgs,
    /// Product to emit.
    #[arg(long, value_enum, default_value = "artifact")]
    pub emit: Emit,
    /// Where to write the product.
    #[arg(long, short, value_name = "FILE")]
    pub output: PathBuf,
    /// Documentation the artifact retains. Never changes executable code or
    /// any semantic digest.
    #[arg(long, value_enum, default_value = "public")]
    pub documentation: Documentation,
    /// Package-local generation state directory (`<package>/.telos/`).
    ///
    /// Required: the caller (Archon) owns state placement. The package root
    /// holds the `.telos` package-root source file, so no directory under it
    /// can be inferred as the state directory.
    #[arg(long, value_name = "DIR")]
    pub state: PathBuf,
    /// Compile without reusing the current generation.
    #[arg(long)]
    pub fresh: bool,
    /// Explain whether this request compiled or reused a generation.
    #[arg(long)]
    pub explain: bool,
}

/// Rendering of `telos doc`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum DocFormat {
    /// Plain text.
    #[default]
    Human,
    /// Markdown.
    Markdown,
    /// Structured JSON.
    Json,
    /// A standalone HTML page.
    Html,
    /// A multi-page static site; `--output` names the site directory.
    Site,
    /// The `ApiDocBundle` JSON the `apps/telos-docs` renderer consumes; `--output` names a
    /// directory (receiving `api-docs.json`) or a file.
    Bundle,
    /// The React documentation site: projects the bundle, builds `apps/telos-docs` with it, and
    /// copies the static result into `--output` (required; see `--web-app`).
    Web,
}

/// Where `telos doc` reads documentation from.
#[derive(Debug, Subcommand)]
pub enum DocSource {
    /// Read the documentation retained in a compiled `.telosc`, without any source.
    Artifact {
        /// The `.telosc` artifact.
        artifact: PathBuf,
    },
    /// Extract all documentation from resolved package sources.
    Source(Box<InputArgs>),
    /// Verify a generated site directory: manifest digests and every relative link and anchor.
    /// Exits with status 1 and lists the problems when any exist.
    CheckSite {
        /// The site directory written by `telos doc --format site`.
        dir: PathBuf,
    },
}

/// Arguments of `telos doc`.
#[derive(Debug, Args)]
pub struct DocArgs {
    /// Output format.
    #[arg(long, value_enum, default_value = "human", global = true)]
    pub format: DocFormat,
    /// Directory (receives `documentation.<ext>`) or file to write instead of standard output.
    /// With `--format site` this is required and names the site directory, which must be
    /// empty, absent, or a previous `telos doc` site.
    #[arg(long, short, value_name = "DIR|FILE", global = true)]
    pub output: Option<PathBuf>,
    /// A dependency artifact to document as a subtree of `--format site`,
    /// `NAME@VERSION=FILE[#DIGEST]` (repeatable). References qualified by the
    /// dependency's module namespace link into it.
    #[arg(long = "with-artifact", value_name = "SPEC", global = true)]
    pub with_artifact: Vec<String>,
    /// The `apps/telos-docs` directory `--format web` builds.
    #[arg(long, value_name = "DIR", default_value = "apps/telos-docs", global = true)]
    pub web_app: PathBuf,
    /// Report documentation diagnostics (dangling documentation, unknown
    /// parameters, unclosed code fences) and exit with status 1 if any exist.
    #[arg(long, global = true)]
    pub check: bool,
    /// Where documentation comes from.
    #[command(subcommand)]
    pub source: DocSource,
}

/// Arguments of `telos run`.
#[derive(Debug, Args)]
pub struct RunArgs {
    /// The package artifact to run.
    pub artifact: PathBuf,
    /// The Universe artifact it was built over.
    #[arg(long, value_name = "FILE")]
    pub universe: PathBuf,
    /// A dependency artifact of the package (repeatable, any order).
    #[arg(long = "with-artifact", value_name = "FILE")]
    pub with_artifact: Vec<PathBuf>,
    /// Program arguments (after `--`), passed verbatim to the guest VM.
    #[arg(last = true, value_name = "ARGS")]
    pub program_args: Vec<std::ffi::OsString>,
}

/// Inspection detail level.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum Detail {
    /// Compact summary with secondary details removed.
    Compact,
    /// Standard presentation (default).
    #[default]
    Normal,
    /// Complete internal details (fingerprints, row indices, internal IDs).
    Full,
}

/// What `telos inspect` shows (retained for backward compatibility).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum Topic {
    /// Header and section directory.
    #[default]
    All,
    /// Artifact header.
    Header,
    /// Section directory.
    Sections,
    /// Module list (needs a decoded package world; not yet available).
    Modules,
    /// Semantic world (not yet available).
    Semantic,
    /// Query image (not yet available).
    Queries,
    /// Metadata (not yet available).
    Metadata,
}

/// Output rendering.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, ValueEnum)]
pub enum Format {
    /// Human-readable text.
    #[default]
    Human,
    /// Structured JSON.
    Json,
}

/// Subcommands of `telos inspect`.
#[derive(Clone, Debug, Subcommand, PartialEq, Eq)]
pub enum InspectCommand {
    /// High-level artifact overview (default).
    Summary,
    /// Statically published CLI schema (source-free).
    Cli,
    /// Container/header contract.
    Header,
    /// Physical section directory.
    Sections {
        /// Optional section name to inspect.
        section: Option<String>,
    },
    /// Artifact size attribution.
    Size {
        #[arg(long)]
        section: Option<String>,
        #[arg(long)]
        top: Option<usize>,
        #[arg(long)]
        owner: Option<String>,
    },
    /// Compare artifact compatibility against current toolchain.
    Compatibility,
    /// External package/module requirements.
    Dependencies,
    /// Check references against explicitly supplied artifacts.
    Composition {
        #[arg(long)]
        universe: Option<PathBuf>,
        #[arg(long = "with-artifact")]
        with_artifact: Vec<PathBuf>,
    },
    /// Module inventory and topology.
    Modules {
        /// Optional module name to inspect.
        module: Option<String>,
        #[arg(long)]
        tree: bool,
        #[arg(long)]
        flat: bool,
        #[arg(long)]
        external_only: bool,
        #[arg(long)]
        with_fingerprints: bool,
    },
    /// Import relationships.
    Imports {
        /// Optional module to inspect imports for.
        module: Option<String>,
    },
    /// Exported API surface.
    Exports {
        #[arg(long)]
        module: Option<String>,
        #[arg(long)]
        kind: Option<String>,
        #[arg(long)]
        public_only: bool,
    },
    /// Declaration/API browser.
    Symbols {
        /// Symbol name or prefix to search for.
        symbol: String,
    },
    /// Incoming/outgoing semantic references.
    References {
        /// Semantic identity to inspect references for.
        identity: String,
        #[arg(long)]
        incoming: bool,
        #[arg(long)]
        outgoing: bool,
        #[arg(long)]
        kind: Option<String>,
    },
    /// Search semantic identities across all retained authority.
    Find {
        /// Query string.
        query: String,
        #[arg(long)]
        exact: bool,
        #[arg(long)]
        kind: Option<String>,
        #[arg(long)]
        module: Option<String>,
        #[arg(long)]
        limit: Option<usize>,
    },
    /// Retained semantic authority overview.
    Semantic {
        #[arg(long)]
        owner: Option<String>,
    },
    /// Type graph and type declarations.
    Types {
        /// Optional type name to inspect.
        r#type: Option<String>,
    },
    /// Trait/conformance and witness inspection.
    Conformances {
        /// Optional type name to inspect conformances for.
        target: Option<String>,
        #[arg(long = "trait")]
        r#trait: Option<String>,
    },
    /// Static/class-level semantic authority.
    Statics {
        /// Optional type or module target.
        target: Option<String>,
    },
    /// Portable query roots and dependency evidence.
    Queries {
        #[arg(long)]
        owner: Option<String>,
        #[arg(long)]
        kind: Option<String>,
    },
    /// Explain artifact-level dependency/change impact.
    Impact {
        /// Entity identity.
        entity: String,
        #[arg(long)]
        incoming: bool,
        #[arg(long)]
        outgoing: bool,
        #[arg(long)]
        depth: Option<usize>,
        #[arg(long)]
        queries_only: bool,
    },
    /// Runtime/reflection metadata.
    Metadata {
        #[arg(long)]
        owner: Option<String>,
    },
    /// Telosdoc/documentation authority.
    Presentation {
        #[arg(long)]
        owner: Option<String>,
        #[arg(long)]
        undocumented: bool,
    },
    /// Source-map coverage and mappings.
    #[command(name = "source-maps")]
    SourceMaps {
        #[arg(long)]
        callable: Option<String>,
    },
    /// Portable executable image.
    Executable {
        #[arg(long)]
        callable: Option<String>,
    },
    /// Disassemble one callable or prototype.
    Disassemble {
        /// Callable to disassemble.
        callable: String,
        #[arg(long)]
        offsets: bool,
        #[arg(long)]
        source: bool,
        #[arg(long)]
        constants: bool,
        #[arg(long)]
        raw_operands: bool,
    },
    /// Executable/semantic call relationships.
    Callgraph {
        /// Callable identity.
        callable: String,
        #[arg(long)]
        incoming: bool,
        #[arg(long)]
        outgoing: bool,
        #[arg(long)]
        depth: Option<usize>,
        #[arg(long)]
        semantic: bool,
        #[arg(long)]
        executable: bool,
    },
    /// Compare two artifacts.
    Diff {
        /// The second artifact to compare against.
        other: PathBuf,
        #[arg(long)]
        owner: Option<String>,
    },
    /// Compare exported/API surfaces.
    #[command(name = "api-diff")]
    ApiDiff {
        /// The second artifact to compare against.
        other: PathBuf,
    },
    /// Compare artifact size attribution.
    #[command(name = "size-diff")]
    SizeDiff {
        /// The second artifact to compare against.
        other: PathBuf,
    },
    /// Run non-authoritative inspection consistency checks.
    Check,
    /// Explain a selected artifact entity in one consolidated view.
    Explain {
        /// Semantic identity to explain.
        identity: String,
    },
}

/// Arguments of `telos inspect`.
#[derive(Debug, Args)]
pub struct InspectArgs {
    /// The `.telosc` artifact.
    pub artifact: PathBuf,
    /// Subcommand to execute (defaults to `summary`).
    #[command(subcommand)]
    pub command: Option<InspectCommand>,
    /// Output format.
    #[arg(long, value_enum, default_value = "human", global = true)]
    pub format: Format,
    /// Level of detail.
    #[arg(long, value_enum, default_value = "normal", global = true)]
    pub detail: Detail,
    /// Color override: auto, always, or never.
    #[arg(long, value_enum, default_value = "auto", global = true)]
    pub color: ColorMode,
    /// Plain ASCII rendering without color or Unicode box drawing.
    #[arg(long, global = true)]
    pub plain: bool,
    /// Emit full 64-char hexadecimal digests instead of truncated ones.
    #[arg(long, global = true)]
    pub full_digests: bool,
}

/// Arguments of `telos verify`.
#[derive(Debug, Args)]
pub struct VerifyArgs {
    /// The `.telosc` artifact.
    pub artifact: PathBuf,
    /// A Universe to also verify package composition against.
    #[arg(long, value_name = "FILE")]
    pub universe: Option<PathBuf>,
    /// Dependency artifacts for composition (repeatable, any order).
    #[arg(long = "with-artifact", value_name = "FILE")]
    pub with_artifact: Vec<PathBuf>,
}

/// Arguments of `telos universe`.
#[derive(Debug, Args)]
pub struct UniverseArgs {
    /// Universe operation to perform.
    #[command(subcommand)]
    pub command: UniverseCommand,
}

/// Operations on the canonical Universe artifact.
#[derive(Debug, Subcommand)]
pub enum UniverseCommand {
    /// Ensure the Universe artifact is up to date, building incrementally if needed.
    Ensure(UniverseBuildArgs),
    /// Build the Universe artifact.
    Build(UniverseBuildArgs),
}

/// Arguments for `telos universe ensure` and `telos universe build`.
#[derive(Debug, Args)]
pub struct UniverseBuildArgs {
    /// Path to `<package>/.telos/` state directory.
    #[arg(long, value_name = "DIR")]
    pub state: PathBuf,
    /// Path to output `.telosc` artifact.
    #[arg(long, short, value_name = "FILE")]
    pub output: PathBuf,
    /// Force a cold build from scratch.
    #[arg(long)]
    pub fresh: bool,
    /// Render build explanation.
    #[arg(long)]
    pub explain: bool,
}

/// Arguments of `telos cli`.
#[derive(Debug, Args)]
pub struct CliToolArgs {
    #[command(subcommand)]
    pub command: CliToolCommand,
}

/// Source-free CLI tooling operations over `CLI_SCHEMA` sections.
#[derive(Debug, Subcommand)]
pub enum CliToolCommand {
    /// Generate shell completion script from a `.telosc` artifact.
    Completions {
        /// The `.telosc` artifact containing `CLI_SCHEMA`.
        artifact: PathBuf,
        /// Target shell: bash, zsh, fish, or powershell.
        #[arg(long)]
        shell: String,
        /// Select a specific CLI target when the artifact declares more than one.
        #[arg(long)]
        target: Option<String>,
    },
    /// Generate command reference documentation from a `.telosc` artifact.
    Doc {
        /// The `.telosc` artifact containing `CLI_SCHEMA`.
        artifact: PathBuf,
        /// Output format: markdown or man.
        #[arg(long, default_value = "markdown")]
        format: String,
        /// Select a specific CLI target when the artifact declares more than one.
        #[arg(long)]
        target: Option<String>,
    },
    /// Compare `CLI_SCHEMA` across two `.telosc` artifacts.
    Diff {
        /// Older baseline `.telosc` artifact.
        old_artifact: PathBuf,
        /// Newer candidate `.telosc` artifact.
        new_artifact: PathBuf,
        /// Output format: text or json.
        #[arg(long, default_value = "text")]
        format: String,
        /// Exit with status 1 when any breaking change is detected.
        #[arg(long)]
        fail_on_breaking: bool,
    },
}
