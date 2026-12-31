use anyhow::{Context, anyhow, bail};
use clap::{Args, Parser, Subcommand};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::{SystemTime, UNIX_EPOCH};
use telos_compiler_artifact::limits::ValidationLimits;
use telos_toolchain_info::{ComponentPaths, GenerationVersions, build_manifest, source_revision, write_generation_manifest};

#[derive(Debug, Parser)]
#[command(name = "cargo xtask", about = "Repository build and release tasks")]
struct Cli {
    #[command(subcommand)]
    command: Task,
}

#[derive(Debug, Subcommand)]
enum Task {
    /// Build and publish one immutable local Archon/Telos/Universe generation.
    Toolchain {
        #[command(subcommand)]
        command: ToolchainTask,
    },
}

#[derive(Debug, Subcommand)]
enum ToolchainTask {
    /// Build the current source and publish it beneath the local Archon data directory.
    PublishLocal(PublishLocalArgs),
}

#[derive(Debug, Args)]
struct PublishLocalArgs {
    /// Exact immutable toolchain version to publish.
    #[arg(long)]
    version: String,
    /// Use an already-built canonical Universe artifact instead of rebuilding it.
    #[arg(long, value_name = "FILE")]
    universe: Option<PathBuf>,
    /// Toolchain storage directory (default: $XDG_DATA_HOME/archon/toolchains or ~/.local/share/archon/toolchains).
    #[arg(long, value_name = "DIR")]
    toolchains_dir: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Task::Toolchain {
            command: ToolchainTask::PublishLocal(args),
        } => publish_local(args),
    };
    match result {
        Ok(path) => {
            println!("published toolchain: {}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("xtask: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn publish_local(args: PublishLocalArgs) -> anyhow::Result<PathBuf> {
    let version = semver::Version::parse(&args.version).context("toolchain version must be an exact semantic version")?;
    let version = version.to_string();
    let workspace = workspace_root();
    let host = rustc_host(&workspace)?;
    let repository_revision = source_revision(env::var("TELOS_SOURCE_REVISION").ok().as_deref(), &workspace);
    if !matches!(repository_revision.len(), 40 | 64) || !repository_revision.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        bail!("cannot publish a generation without a source revision; set TELOS_SOURCE_REVISION or run inside a Git checkout");
    }
    let epoch = build_epoch()?;
    let target_dir = target_dir(&workspace)?;
    let toolchains_dir = resolve_toolchains_dir(args.toolchains_dir)?;
    let destination = toolchains_dir.join(&version).join(&host);
    if destination.exists() {
        bail!(
            "toolchain generation already exists at {}; published generations are immutable",
            destination.display()
        );
    }
    let parent = destination.parent().ok_or_else(|| anyhow!("toolchain destination has no parent"))?;
    fs::create_dir_all(parent).with_context(|| format!("cannot create toolchain directory {}", parent.display()))?;
    let staging = parent.join(format!(".staging-{}-{}", std::process::id(), epoch));
    fs::create_dir(&staging).with_context(|| format!("cannot create staging directory {}", staging.display()))?;

    let result = publish_into_staging(
        &workspace,
        &target_dir,
        &staging,
        &version,
        &host,
        &repository_revision,
        &epoch,
        args.universe.as_deref(),
    );
    if let Err(error) = result {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }

    if destination.exists() {
        let _ = fs::remove_dir_all(&staging);
        bail!(
            "toolchain generation appeared during publication at {}; refusing to replace it",
            destination.display()
        );
    }
    if let Err(error) = fs::rename(&staging, &destination) {
        let _ = fs::remove_dir_all(&staging);
        return Err(error).with_context(|| format!("cannot publish generation at {}", destination.display()));
    }
    Ok(destination)
}

#[allow(clippy::too_many_arguments)]
fn publish_into_staging(
    workspace: &Path,
    target_dir: &Path,
    staging: &Path,
    toolchain_version: &str,
    host: &str,
    revision: &str,
    epoch: &str,
    universe_argument: Option<&Path>,
) -> anyhow::Result<()> {
    let mut cargo = Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    cargo
        .current_dir(workspace)
        .args(["build", "--release", "--package", "archon", "--package", "telos-cli", "--target-dir"]);
    cargo.arg(target_dir);
    cargo
        .env("TELOS_UNIVERSE_SOURCE", "embedded")
        .env("TELOS_SOURCE_REVISION", revision)
        .env("SOURCE_DATE_EPOCH", epoch);
    run(cargo, "build Archon and Telos")?;

    let archon_source = executable_path(target_dir, "archon");
    let telos_source = executable_path(target_dir, "telos");
    let archon_info = binary_info(&archon_source, "archon")?;
    let telos_info = binary_info(&telos_source, "telos")?;
    let expected_built_at = telos_toolchain_info::format_epoch_utc(epoch.parse().context("build epoch must be integer Unix seconds")?)?;
    for (name, info) in [("archon", &archon_info), ("telos", &telos_info)] {
        if info.source_revision != revision || info.host != host || info.built_at != expected_built_at || info.universe_mode != "embedded" {
            bail!(
                "{name} build provenance does not match the requested generation (revision={}, host={}, build_time={}, universe={})",
                info.source_revision,
                info.host,
                info.built_at,
                info.universe_mode
            );
        }
    }

    let staging_bin = staging.join("bin");
    let staging_lib = staging.join("lib/telos");
    fs::create_dir_all(&staging_bin).context("cannot create staged binary directory")?;
    fs::create_dir_all(&staging_lib).context("cannot create staged library directory")?;
    let archon_relative = format!("bin/{}", executable_name("archon"));
    let telos_relative = format!("bin/{}", executable_name("telos"));
    let universe_relative = "lib/telos/universe.telosc".to_owned();
    fs::copy(&archon_source, staging.join(&archon_relative)).with_context(|| format!("cannot stage {}", archon_source.display()))?;
    fs::copy(&telos_source, staging.join(&telos_relative)).with_context(|| format!("cannot stage {}", telos_source.display()))?;

    if let Some(universe) = universe_argument {
        copy_validated_universe(universe, &staging.join(&universe_relative))?;
    } else {
        build_universe(telos_source.as_path(), staging, workspace)?;
    }
    validate_universe(&staging.join(&universe_relative))?;

    let components = ComponentPaths {
        archon: archon_relative,
        telos: telos_relative,
        universe: universe_relative,
    };
    let manifest = build_manifest(
        staging,
        GenerationVersions {
            toolchain: toolchain_version.into(),
            archon: archon_info.version,
            telos: telos_info.version,
        },
        host.into(),
        revision.into(),
        components,
    )?;
    fs::write(
        staging.join("toolchain.toml"),
        format!(
            "id = \"{toolchain_version}\"\ncompatibility = \"{}\"\nuniverse = \"{}\"\n",
            manifest.digests.compatibility, manifest.components.universe
        ),
    )
    .context("cannot write the Archon toolchain descriptor")?;
    write_generation_manifest(staging, &manifest).context("cannot write the verified generation manifest")?;
    Ok(())
}

fn build_universe(telos: &Path, staging: &Path, workspace: &Path) -> anyhow::Result<()> {
    let scratch = tempfile::tempdir().context("cannot allocate Universe build state")?;
    let output = staging.join("lib/telos/universe.telosc");
    let mut command = Command::new(telos);
    command
        .current_dir(workspace)
        .args(["universe", "build", "--state"])
        .arg(scratch.path().join("state"))
        .arg("--output")
        .arg(&output)
        .arg("--fresh")
        .env("TELOS_UNIVERSE_SOURCE", "embedded")
        .env("TELOS_UNIVERSE_ARTIFACT", scratch.path().join("bootstrap.telosc"))
        .env("TELOS_UNIVERSE_STATE", scratch.path().join("bootstrap-state"));
    run(command, "build the canonical Universe artifact")
}

fn copy_validated_universe(source: &Path, destination: &Path) -> anyhow::Result<()> {
    validate_universe(source)?;
    fs::copy(source, destination).with_context(|| format!("cannot copy Universe artifact {}", source.display()))?;
    Ok(())
}

fn validate_universe(path: &Path) -> anyhow::Result<()> {
    telos_core::modules::canonical_artifact::load_universe_telosc(path, &ValidationLimits::default())
        .with_context(|| format!("selected Universe artifact {} is invalid", path.display()))?;
    Ok(())
}

struct BinaryInfo {
    version: String,
    built_at: String,
    source_revision: String,
    host: String,
    universe_mode: String,
}

fn binary_info(binary: &Path, expected_name: &str) -> anyhow::Result<BinaryInfo> {
    let output = Command::new(binary)
        .args(["--version", "--verbose"])
        .output()
        .with_context(|| format!("cannot inspect {}", binary.display()))?;
    if !output.status.success() {
        bail!("{} --version --verbose failed", binary.display());
    }
    let text = String::from_utf8(output.stdout).context("version output was not UTF-8")?;
    let mut lines = text.lines();
    let line = lines.next().unwrap_or_default();
    let mut fields = line.split_whitespace();
    let name = fields.next().unwrap_or_default();
    let version = fields.next().unwrap_or_default();
    if name != expected_name || version.is_empty() || fields.next().is_some() {
        bail!("unexpected version output from {}: {line}", binary.display());
    }
    let parsed = semver::Version::parse(version).with_context(|| format!("{expected_name} reported a non-semver version"))?;
    let details = lines.filter_map(|line| line.split_once(": ")).collect::<std::collections::BTreeMap<_, _>>();
    let required = |name: &str| {
        details
            .get(name)
            .copied()
            .ok_or_else(|| anyhow!("{expected_name} version output is missing `{name}`"))
    };
    Ok(BinaryInfo {
        version: parsed.to_string(),
        built_at: required("Built at")?.to_owned(),
        source_revision: required("Source revision")?.to_owned(),
        host: required("Host target")?.to_owned(),
        universe_mode: required("Universe")?.to_owned(),
    })
}

fn run(mut command: Command, description: &str) -> anyhow::Result<()> {
    let status = command.status().with_context(|| format!("cannot {description}"))?;
    if !status.success() {
        bail!("failed to {description} (status {status})");
    }
    Ok(())
}

fn rustc_host(workspace: &Path) -> anyhow::Result<String> {
    let output = Command::new(env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .current_dir(workspace)
        .arg("-vV")
        .output()
        .context("cannot query the Rust compiler host")?;
    if !output.status.success() {
        bail!("rustc -vV failed");
    }
    let text = String::from_utf8(output.stdout).context("rustc -vV output was not UTF-8")?;
    text.lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(str::to_owned)
        .ok_or_else(|| anyhow!("rustc -vV did not report a host target"))
}

fn build_epoch() -> anyhow::Result<String> {
    if let Some(value) = env::var_os("SOURCE_DATE_EPOCH") {
        let value = value
            .into_string()
            .map_err(|_| anyhow!("SOURCE_DATE_EPOCH must be UTF-8 integer Unix seconds"))?;
        let seconds = value.parse::<i64>().context("SOURCE_DATE_EPOCH must be integer Unix seconds")?;
        telos_toolchain_info::format_epoch_utc(seconds).context("SOURCE_DATE_EPOCH is outside the supported timestamp range")?;
        return Ok(value);
    }
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system clock is before the Unix epoch")?
        .as_secs();
    i64::try_from(seconds)
        .context("system clock timestamp is outside the supported range")
        .map(|seconds| seconds.to_string())
}

fn target_dir(workspace: &Path) -> anyhow::Result<PathBuf> {
    let current = env::current_dir().context("cannot resolve current directory")?;
    let target = env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| workspace.join("target"));
    Ok(if target.is_absolute() { target } else { current.join(target) })
}

fn resolve_toolchains_dir(override_dir: Option<PathBuf>) -> anyhow::Result<PathBuf> {
    if let Some(path) = override_dir {
        return Ok(path);
    }
    if let Some(data_home) = env::var_os("XDG_DATA_HOME").filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(data_home).join("archon/toolchains"));
    }
    #[cfg(windows)]
    if let Some(local_app_data) = env::var_os("LOCALAPPDATA").filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(local_app_data).join("Archon/toolchains"));
    }
    let home = env::var_os("HOME").ok_or_else(|| anyhow!("cannot resolve the user home; pass --toolchains-dir"))?;
    Ok(PathBuf::from(home).join(".local/share/archon/toolchains"))
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("xtask is located under tools/")
        .to_path_buf()
}

fn executable_name(name: &str) -> String {
    if cfg!(windows) { format!("{name}.exe") } else { name.into() }
}

fn executable_path(target_dir: &Path, name: &str) -> PathBuf {
    target_dir.join("release").join(executable_name(name))
}
