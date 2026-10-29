//! Project and package scaffolding for `archon new` and `archon init`.
//!
//! Conforms to INV-S1, Patch P2.14, and Patch P2.15.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use telos_common::source_layout::{MAIN_SOURCE_FILE, PACKAGE_ROOT_FILE, SOURCE_SUFFIX, SourceFileName, classify_source_file_name};
use telos_modules::identity::ModuleComponent;
use telos_modules::manifest::{MANIFEST_FILE_NAME, Manifest, PackageName};
use thiserror::Error;

const RESERVED_NAMESPACES: [&str; 3] = ["core", "universe", "std"];

/// Mode of operation: creating a new directory vs initializing in place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScaffoldMode {
    New,
    Init,
}

/// Selected package template.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PackageTemplateKind {
    Bin,
    Lib,
}

impl fmt::Display for PackageTemplateKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bin => write!(f, "binary"),
            Self::Lib => write!(f, "library"),
        }
    }
}

/// Git repository initialization behavior.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GitMode {
    #[default]
    Auto,
    Force,
    Disable,
}

/// Options configuring package scaffolding.
#[derive(Clone, Debug)]
pub struct ScaffoldOptions {
    pub path: PathBuf,
    pub mode: ScaffoldMode,
    pub template: Option<PackageTemplateKind>,
    pub name: Option<String>,
    pub namespace: Option<String>,
    pub git: GitMode,
    pub quiet: bool,
    pub verbose: bool,
}

/// Successful scaffolding summary report.
#[derive(Clone, Debug)]
pub struct ScaffoldReport {
    pub mode: ScaffoldMode,
    pub template: PackageTemplateKind,
    pub package_name: String,
    pub namespace: String,
    pub root_dir: PathBuf,
    pub manifest_path: PathBuf,
    pub created_files: Vec<String>,
}

/// Errors occurring during package scaffolding.
#[derive(Debug, Error)]
pub enum ScaffoldError {
    #[error("target path `{0}` already exists as a file")]
    PathExists(PathBuf),

    #[error("cannot initialize package: `{MANIFEST_FILE_NAME}` already exists at `{}`", path.display())]
    ProjectAlreadyExists { path: PathBuf, name: String },

    #[error("destination `{}` is not empty", path.display())]
    DirNotEmpty { path: PathBuf },

    #[error("`{0}` is not a valid package name: {1}")]
    InvalidName(String, String),

    #[error("`{0}` is not a valid namespace identifier: {1}")]
    InvalidNamespace(String, String),

    #[error("`{0}` is a reserved import root (reserved: core, universe, std)")]
    ReservedNamespace(String),

    #[error("git initialization failed: {0}")]
    GitInitFailed(String),

    #[error("I/O error during scaffolding: {0}")]
    Io(#[from] std::io::Error),

    #[error("generated manifest is invalid: {0}")]
    InvalidManifest(String),
}

impl ScaffoldError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::PathExists(_) => "ARCHON-NEW-PATH-EXISTS",
            Self::ProjectAlreadyExists { .. } => "ARCHON-PROJECT-ALREADY-EXISTS",
            Self::DirNotEmpty { .. } => "ARCHON-NEW-DIR-NOT-EMPTY",
            Self::InvalidName(..) => "ARCHON-MANIFEST-INVALID-NAME",
            Self::InvalidNamespace(..) => "ARCHON-MANIFEST-INVALID-NAME",
            Self::ReservedNamespace(_) => "ARCHON-MANIFEST-RESERVED-NAMESPACE",
            Self::GitInitFailed(_) => "ARCHON-GIT-INIT-FAILED",
            Self::Io(_) => "ARCHON-MANIFEST-IO",
            Self::InvalidManifest(_) => "ARCHON-MANIFEST-INVALID",
        }
    }
}

/// Scaffolds a new package or initializes an existing directory.
pub fn scaffold_package(options: &ScaffoldOptions) -> Result<ScaffoldReport, ScaffoldError> {
    let target_dir = if options.path.is_relative() {
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(&options.path)
    } else {
        options.path.clone()
    };

    // Determine package name
    let raw_name = match &options.name {
        Some(n) => n.clone(),
        None => {
            let file_name = options.path.file_name().and_then(|n| n.to_str()).unwrap_or("package");
            if file_name == "." || file_name.is_empty() {
                target_dir.file_name().and_then(|n| n.to_str()).unwrap_or("package").to_string()
            } else {
                file_name.to_string()
            }
        }
    };

    let parsed_pkg_name = PackageName::parse(&raw_name).map_err(|e| ScaffoldError::InvalidName(raw_name.clone(), e.to_string()))?;

    // Determine namespace
    let namespace = match &options.namespace {
        Some(ns) => {
            let component = ModuleComponent::from_identifier(ns).map_err(|e| ScaffoldError::InvalidNamespace(ns.clone(), e.to_string()))?;
            component.as_str().to_string()
        }
        None => parsed_pkg_name.identity().as_str().to_string(),
    };

    if RESERVED_NAMESPACES.contains(&namespace.as_str()) {
        return Err(ScaffoldError::ReservedNamespace(namespace));
    }

    match options.mode {
        ScaffoldMode::New => scaffold_new(&target_dir, options, &raw_name, &namespace),
        ScaffoldMode::Init => scaffold_init(&target_dir, options, &raw_name, &namespace),
    }
}

fn scaffold_new(target_dir: &Path, options: &ScaffoldOptions, name: &str, namespace: &str) -> Result<ScaffoldReport, ScaffoldError> {
    if target_dir.is_file() {
        return Err(ScaffoldError::PathExists(target_dir.to_path_buf()));
    }

    let existing_empty_dir = if target_dir.is_dir() {
        let manifest_path = target_dir.join(MANIFEST_FILE_NAME);
        if manifest_path.is_file() {
            return Err(ScaffoldError::ProjectAlreadyExists {
                path: manifest_path,
                name: name.to_string(),
            });
        }
        let is_empty = fs::read_dir(target_dir)?.next().is_none();
        if !is_empty {
            return Err(ScaffoldError::DirNotEmpty {
                path: target_dir.to_path_buf(),
            });
        }
        true
    } else {
        false
    };

    let template = options.template.unwrap_or(PackageTemplateKind::Bin);
    let parent = target_dir.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;

    // Exclusive staging directory allocation (retry on collision)
    static STAGE_COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut staging_dir = None;
    for _ in 0..10 {
        let nonce = STAGE_COUNTER.fetch_add(1, Ordering::Relaxed);
        let candidate = parent.join(format!(
            ".archon-new.{}.{}.{}",
            std::process::id(),
            nonce,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        if fs::create_dir(&candidate).is_ok() {
            staging_dir = Some(candidate);
            break;
        }
    }

    let staging_dir = staging_dir.ok_or_else(|| {
        ScaffoldError::Io(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "failed to allocate exclusive staging directory",
        ))
    })?;

    let mut created_files = Vec::new();
    let res = (|| -> Result<(), ScaffoldError> {
        write_scaffold_files(&staging_dir, template, name, namespace, &mut created_files)?;
        let manifest_text = fs::read_to_string(staging_dir.join(MANIFEST_FILE_NAME))?;
        Manifest::parse(&manifest_text).map_err(|e| ScaffoldError::InvalidManifest(e.to_string()))?;
        Ok(())
    })();

    if let Err(e) = res {
        let _ = fs::remove_dir_all(&staging_dir);
        return Err(e);
    }

    if existing_empty_dir {
        for file in &created_files {
            let src = staging_dir.join(file);
            let dst = target_dir.join(file);
            if let Some(p) = dst.parent() {
                fs::create_dir_all(p)?;
            }
            fs::rename(&src, &dst)?;
        }
        let _ = fs::remove_dir_all(&staging_dir);
    } else {
        fs::rename(&staging_dir, target_dir)?;
    }

    maybe_init_git(target_dir, options.git)?;

    Ok(ScaffoldReport {
        mode: ScaffoldMode::New,
        template,
        package_name: name.to_string(),
        namespace: namespace.to_string(),
        root_dir: target_dir.to_path_buf(),
        manifest_path: target_dir.join(MANIFEST_FILE_NAME),
        created_files,
    })
}

fn scaffold_init(target_dir: &Path, options: &ScaffoldOptions, name: &str, namespace: &str) -> Result<ScaffoldReport, ScaffoldError> {
    if target_dir.is_file() {
        return Err(ScaffoldError::PathExists(target_dir.to_path_buf()));
    }
    fs::create_dir_all(target_dir)?;

    let manifest_path = target_dir.join(MANIFEST_FILE_NAME);
    if manifest_path.is_file() {
        return Err(ScaffoldError::ProjectAlreadyExists {
            path: manifest_path,
            name: name.to_string(),
        });
    }

    let src_dir = target_dir.join("src");
    let has_existing_sources = src_dir.is_dir() && has_user_source_files(&src_dir);

    // Infer template if omitted
    let template = match options.template {
        Some(t) => t,
        None => {
            if src_dir.join(MAIN_SOURCE_FILE).exists() {
                PackageTemplateKind::Bin
            } else if src_dir.join(format!("lib{SOURCE_SUFFIX}")).exists() || has_existing_sources {
                PackageTemplateKind::Lib
            } else {
                PackageTemplateKind::Bin
            }
        }
    };

    // Transactional init: keep track of newly created files to rollback on failure
    let mut created_files = Vec::new();
    let mut newly_created_paths = Vec::new();

    let res = (|| -> Result<(), ScaffoldError> {
        // 1. Archon.toml
        let manifest_content = generate_manifest_content(template, name, namespace);
        fs::write(&manifest_path, &manifest_content)?;
        created_files.push(MANIFEST_FILE_NAME.to_string());
        newly_created_paths.push(manifest_path.clone());

        // Validate generated manifest immediately
        Manifest::parse(&manifest_content).map_err(|e| ScaffoldError::InvalidManifest(e.to_string()))?;

        // 2. src/ directory
        if !src_dir.exists() {
            fs::create_dir_all(&src_dir)?;
            newly_created_paths.push(src_dir.clone());
        }

        // 3. Package-root source.
        let pkg_ph = src_dir.join(PACKAGE_ROOT_FILE);
        if !pkg_ph.exists() {
            let expose_str = exposed_modules_in_dir(&src_dir, template);
            fs::write(&pkg_ph, format!("// {namespace} package root\n{expose_str}"))?;
            created_files.push(format!("src/{PACKAGE_ROOT_FILE}"));
            newly_created_paths.push(pkg_ph);
        }

        // 4. Entry module
        match template {
            PackageTemplateKind::Bin => {
                let main_ph = src_dir.join(MAIN_SOURCE_FILE);
                // If explicit --bin or no existing sources, ensure the entry source exists.
                if !main_ph.exists() {
                    fs::write(&main_ph, "System.print(\"Hello, world!\")\n")?;
                    created_files.push(format!("src/{MAIN_SOURCE_FILE}"));
                    newly_created_paths.push(main_ph);
                }
            }
            PackageTemplateKind::Lib => {
                let lib_name = format!("lib{SOURCE_SUFFIX}");
                let lib_ph = src_dir.join(&lib_name);
                let mut created_lib = false;
                if !lib_ph.exists() && !has_existing_sources {
                    fs::write(&lib_ph, "const VERSION: String = \"0.1.0\"\n\nexport VERSION\n")?;
                    created_files.push(format!("src/{lib_name}"));
                    newly_created_paths.push(lib_ph);
                    created_lib = true;
                }

                let tests_dir = target_dir.join("tests");
                if !tests_dir.exists() {
                    fs::create_dir_all(&tests_dir)?;
                    newly_created_paths.push(tests_dir.clone());
                }

                let tests_pkg_ph = tests_dir.join(PACKAGE_ROOT_FILE);
                if !tests_pkg_ph.exists() {
                    fs::write(&tests_pkg_ph, format!("// {namespace}_tests world root\nexpose .smoke\n"))?;
                    created_files.push(format!("tests/{PACKAGE_ROOT_FILE}"));
                    newly_created_paths.push(tests_pkg_ph);
                }

                let smoke_name = format!("smoke{SOURCE_SUFFIX}");
                let smoke_ph = tests_dir.join(&smoke_name);
                if !smoke_ph.exists() {
                    let smoke_content = if created_lib {
                        // Fresh library: smoke test tests generated lib.VERSION
                        format!(
                            "from {namespace}.lib import VERSION\n\nif VERSION == \"0.1.0\" {{\n  System.print(\"##archon-test\\tpass\\tsmoke\\tversion\\t\")\n}} else {{\n  System.print(\"##archon-test\\tfail\\tsmoke\\tversion\\texpected 0.1.0\")\n}}\n"
                        )
                    } else {
                        // Existing-source library: do not assume a nonexistent .lib.VERSION
                        "System.print(\"##archon-test\\tpass\\tsmoke\\tpackage\\t\")\n".to_string()
                    };
                    fs::write(&smoke_ph, smoke_content)?;
                    created_files.push(format!("tests/{smoke_name}"));
                    newly_created_paths.push(smoke_ph);
                }
            }
        }

        // 5. .gitignore
        let gitignore_path = target_dir.join(".gitignore");
        if gitignore_path.exists() {
            let existing = fs::read_to_string(&gitignore_path)?;
            if !existing.lines().any(|l| l.trim() == "/.telos/" || l.trim() == ".telos") {
                let mut updated = existing;
                if !updated.ends_with('\n') && !updated.is_empty() {
                    updated.push('\n');
                }
                updated.push_str("/.telos/\n");
                fs::write(&gitignore_path, updated)?;
            }
        } else {
            fs::write(&gitignore_path, "/.telos/\n")?;
            created_files.push(".gitignore".to_string());
            newly_created_paths.push(gitignore_path);
        }

        maybe_init_git(target_dir, options.git)?;
        Ok(())
    })();

    if let Err(e) = res {
        // Rollback newly created files in reverse order
        for path in newly_created_paths.into_iter().rev() {
            if path.is_file() {
                let _ = fs::remove_file(&path);
            } else if path.is_dir() {
                let _ = fs::remove_dir(&path);
            }
        }
        return Err(e);
    }

    Ok(ScaffoldReport {
        mode: ScaffoldMode::Init,
        template,
        package_name: name.to_string(),
        namespace: namespace.to_string(),
        root_dir: target_dir.to_path_buf(),
        manifest_path,
        created_files,
    })
}

fn write_scaffold_files(root: &Path, template: PackageTemplateKind, name: &str, namespace: &str, created: &mut Vec<String>) -> Result<(), ScaffoldError> {
    // 1. Archon.toml
    let manifest_content = generate_manifest_content(template, name, namespace);
    let manifest_path = root.join(MANIFEST_FILE_NAME);
    fs::write(manifest_path, manifest_content)?;
    created.push(MANIFEST_FILE_NAME.to_string());

    // 2. .gitignore
    let gitignore_path = root.join(".gitignore");
    fs::write(gitignore_path, "/.telos/\n")?;
    created.push(".gitignore".to_string());

    // 3. src/
    let src_dir = root.join("src");
    fs::create_dir_all(&src_dir)?;

    let package_ph = src_dir.join(PACKAGE_ROOT_FILE);
    match template {
        PackageTemplateKind::Bin => {
            fs::write(package_ph, format!("// {namespace} package root\nexpose .main\n"))?;
            created.push(format!("src/{PACKAGE_ROOT_FILE}"));

            let main_ph = src_dir.join(MAIN_SOURCE_FILE);
            fs::write(main_ph, "System.print(\"Hello, world!\")\n")?;
            created.push(format!("src/{MAIN_SOURCE_FILE}"));
        }
        PackageTemplateKind::Lib => {
            fs::write(package_ph, format!("// {namespace} package root\nexpose .lib\n"))?;
            created.push(format!("src/{PACKAGE_ROOT_FILE}"));

            let lib_name = format!("lib{SOURCE_SUFFIX}");
            let lib_ph = src_dir.join(&lib_name);
            fs::write(lib_ph, "const VERSION: String = \"0.1.0\"\n\nexport VERSION\n")?;
            created.push(format!("src/{lib_name}"));

            let tests_dir = root.join("tests");
            fs::create_dir_all(&tests_dir)?;

            let tests_pkg_ph = tests_dir.join(PACKAGE_ROOT_FILE);
            fs::write(tests_pkg_ph, format!("// {namespace}_tests world root\nexpose .smoke\n"))?;
            created.push(format!("tests/{PACKAGE_ROOT_FILE}"));

            let smoke_name = format!("smoke{SOURCE_SUFFIX}");
            let smoke_ph = tests_dir.join(&smoke_name);
            fs::write(
                smoke_ph,
                format!(
                    "from {namespace}.lib import VERSION\n\nif VERSION == \"0.1.0\" {{\n  System.print(\"##archon-test\\tpass\\tsmoke\\tversion\\t\")\n}} else {{\n  System.print(\"##archon-test\\tfail\\tsmoke\\tversion\\texpected 0.1.0\")\n}}\n"
                ),
            )?;
            created.push(format!("tests/{smoke_name}"));
        }
    }

    Ok(())
}

fn generate_manifest_content(template: PackageTemplateKind, name: &str, namespace: &str) -> String {
    match template {
        PackageTemplateKind::Bin => format!(
            r#"[package]
name = "{name}"
namespace = "{namespace}"
version = "0.1.0"

[[bin]]
name = "{name}"
entry = "{namespace}.main"
"#
        ),
        PackageTemplateKind::Lib => format!(
            r#"[package]
name = "{name}"
namespace = "{namespace}"
version = "0.1.0"

[lib]

[tests]
namespace = "{namespace}_tests"

[[test]]
name = "smoke"
entry = "{namespace}_tests.smoke"
"#
        ),
    }
}

fn exposed_modules_in_dir(dir: &Path, template: PackageTemplateKind) -> String {
    let mut modules = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
                let stem = match classify_source_file_name(name) {
                    SourceFileName::Main => Some("main"),
                    SourceFileName::Module(stem) => Some(stem),
                    SourceFileName::PackageRoot | SourceFileName::ForbiddenPackageRoot(_) | SourceFileName::NotSource => None,
                };
                if let Some(stem) = stem
                    && let Ok(comp) = ModuleComponent::from_physical(stem)
                {
                    modules.push(format!("expose .{}\n", comp.as_str()));
                }
            }
        }
    }
    modules.sort();
    modules.dedup();
    if modules.is_empty() {
        match template {
            PackageTemplateKind::Bin => "expose .main\n".to_string(),
            PackageTemplateKind::Lib => "expose .lib\n".to_string(),
        }
    } else {
        modules.join("")
    }
}

fn has_user_source_files(dir: &Path) -> bool {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if matches!(
                path.file_name().and_then(|name| name.to_str()).map(classify_source_file_name),
                Some(SourceFileName::Main | SourceFileName::Module(_))
            ) {
                return true;
            }
        }
    }
    false
}

fn maybe_init_git(root: &Path, git: GitMode) -> Result<(), ScaffoldError> {
    match git {
        GitMode::Disable => Ok(()),
        GitMode::Force => {
            let output = std::process::Command::new("git")
                .arg("init")
                .arg("--quiet")
                .arg(root)
                .output()
                .map_err(|e| ScaffoldError::GitInitFailed(e.to_string()))?;
            if !output.status.success() {
                return Err(ScaffoldError::GitInitFailed(String::from_utf8_lossy(&output.stderr).to_string()));
            }
            Ok(())
        }
        GitMode::Auto => {
            let is_inside_git = root.ancestors().any(|d| d.join(".git").exists());
            if !is_inside_git {
                let _ = std::process::Command::new("git").arg("init").arg("--quiet").arg(root).output();
            }
            Ok(())
        }
    }
}
