//! Generates the builtin Universe catalog and embedded-source lookup from the
//! `packages/universe/src` directory tree, so the tree is the only source of truth.
//!
//! Mapping: a directory with `.telos` is a package node; any other `*.telos`
//! file is a module node named by its stem. Hyphens in file or directory names
//! become underscores in module paths.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use telos_common::identity::BUILTIN_UNIVERSE;
use telos_common::source_layout::{PACKAGE_ROOT_FILE, SourceFileName, classify_source_file_name};

struct Node {
    path: Vec<String>,
    package: bool,
    file: PathBuf,
    children: Vec<String>,
}

fn component(name: &str) -> String {
    name.replace('-', "_")
}

/// Child names of a package, ordered by `expose .child` lines first, then alphabetically.
fn ordered(mut found: Vec<String>, package_source: &str) -> Vec<String> {
    found.sort();
    let mut out = Vec::new();
    for line in package_source.lines() {
        if let Some(rest) = line.trim().strip_prefix("expose .") {
            let name = rest.split_whitespace().next().unwrap_or("").to_string();
            if let Some(index) = found.iter().position(|candidate| *candidate == name) {
                out.push(found.remove(index));
            }
        }
    }
    out.extend(found);
    out
}

fn walk(dir: &Path, path: Vec<String>, nodes: &mut Vec<Node>) {
    let package_file = dir.join(PACKAGE_ROOT_FILE);
    let source = fs::read_to_string(&package_file).unwrap_or_else(|error| panic!("{} must exist: {error}", package_file.display()));
    let mut subdirs = Vec::new();
    let mut names = Vec::new();
    let mut physical_names = std::collections::BTreeMap::<String, PathBuf>::new();
    for entry in fs::read_dir(dir).expect("read universe directory") {
        let entry = entry.expect("universe directory entry").path();
        let name = entry.file_name().unwrap().to_string_lossy().into_owned();
        if entry.is_dir() {
            // `.telos/` is generated project state, not a source namespace.
            if name.starts_with('.') {
                continue;
            }
            let normalized = component(&name);
            record_name(&mut physical_names, &normalized, &entry, dir);
            names.push(normalized.clone());
            subdirs.push((normalized, entry));
        } else if entry.is_file() {
            let source_stem = match classify_source_file_name(&name) {
                SourceFileName::PackageRoot => continue,
                SourceFileName::Main => "main",
                SourceFileName::Module(stem) => stem,
                SourceFileName::ForbiddenPackageRoot(forbidden) => {
                    panic!("forbidden package-root source filename `{forbidden}` under {}", dir.display());
                }
                SourceFileName::NotSource => continue,
            };
            let stem = component(source_stem);
            record_name(&mut physical_names, &stem, &entry, dir);
            names.push(stem.clone());
            nodes.push(Node {
                path: [path.clone(), vec![stem]].concat(),
                package: false,
                file: entry,
                children: Vec::new(),
            });
        }
    }
    let children = ordered(names, &source);
    nodes.push(Node {
        path: path.clone(),
        package: true,
        file: package_file,
        children,
    });
    for (name, sub) in subdirs {
        walk(&sub, [path.clone(), vec![name]].concat(), nodes);
    }
}

fn record_name(names: &mut std::collections::BTreeMap<String, PathBuf>, normalized: &str, path: &Path, parent: &Path) {
    if let Some(previous) = names.insert(normalized.to_owned(), path.to_path_buf()) {
        panic!(
            "canonical Universe source paths normalize to the same module `{normalized}` under {}: {} and {}",
            parent.display(),
            previous.display(),
            path.display()
        );
    }
}

fn validate_builtin_manifest(path: &Path) {
    let source = fs::read_to_string(path).unwrap_or_else(|error| panic!("{} must be readable: {error}", path.display()));
    let manifest: toml::Value = source.parse().unwrap_or_else(|error| panic!("{} must be valid TOML: {error}", path.display()));
    let package = manifest
        .get("package")
        .and_then(toml::Value::as_table)
        .unwrap_or_else(|| panic!("{} must contain a [package] table", path.display()));
    let field = |name: &str| {
        package
            .get(name)
            .and_then(toml::Value::as_str)
            .unwrap_or_else(|| panic!("{} must define [package].{name} as a string", path.display()))
    };
    let (name, namespace, version) = (field("name"), field("namespace"), field("version"));
    if !BUILTIN_UNIVERSE.matches(name, namespace, version) {
        panic!(
            "{} identifies {name}@{version} in namespace {namespace:?}; expected builtin Universe {}@{} in namespace {:?}. Update the shared builtin descriptor and all stable-identity consumers together.",
            path.display(),
            BUILTIN_UNIVERSE.name,
            BUILTIN_UNIVERSE.version,
            BUILTIN_UNIVERSE.namespace
        );
    }
}

fn quoted(path: &[String]) -> String {
    format!("&[{}]", path.iter().map(|part| format!("{part:?}")).collect::<Vec<_>>().join(", "))
}

/// Same domain/framing as the artifact Universe source digest. Build-time
/// computation lets embedded consumers establish source identity without
/// invoking the source provider or parsing any source at runtime.
fn embedded_source_digest(nodes: &[Node]) -> [u8; 32] {
    let mut hash = blake3::Hasher::new();
    let domain = b"telos.telosc.v1.source";
    hash.update(&(domain.len() as u32).to_le_bytes());
    hash.update(domain);
    hash.update(&[0xff]);
    for node in nodes {
        let module = if node.path.is_empty() {
            "universe:<root>".to_string()
        } else {
            format!("universe:{}", node.path.join("."))
        };
        let source = fs::read(&node.file).expect("read embedded Universe source");
        hash.update(&(module.len() as u64).to_le_bytes());
        hash.update(module.as_bytes());
        hash.update(&(source.len() as u64).to_le_bytes());
        hash.update(&source);
    }
    *hash.finalize().as_bytes()
}

fn main() {
    let modules_root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let manifest = modules_root.join("../packages/universe/Archon.toml");
    println!("cargo:rerun-if-env-changed=TELOS_UNIVERSE_SOURCE");
    println!("cargo:rerun-if-changed={}", manifest.display());
    validate_builtin_manifest(&manifest);
    let root = modules_root.join("../packages/universe/src");
    let root = root.canonicalize().expect("packages/universe/src exists");

    let source_mode = std::env::var("TELOS_UNIVERSE_SOURCE").unwrap_or_else(|_| "embedded".to_string());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("universe_catalog.rs");

    if source_mode == "live" {
        println!("cargo:rerun-if-changed=build.rs");
        let content = format!(
            "pub const UNIVERSE_SOURCE_MODE: &str = \"live\";\n\
             pub const UNIVERSE_ROOT_PATH: &str = {:?};\n\
             pub const EMBEDDED_UNIVERSE_NODES: &[UniverseNodeSpec] = &[];\n\
             pub const EMBEDDED_UNIVERSE_SOURCE_DIGEST: Option<[u8; 32]> = None;\n\
             fn embedded_source(_components: &[&str]) -> Option<&'static str> {{\n    None\n}}\n",
            root.display().to_string()
        );
        fs::write(out, content).expect("write universe catalog");
        return;
    }

    println!("cargo:rerun-if-changed={}", root.display());
    let mut nodes = Vec::new();
    walk(&root, Vec::new(), &mut nodes);
    nodes.sort_by(|a, b| a.path.cmp(&b.path));

    let mut catalog = format!(
        "pub const UNIVERSE_SOURCE_MODE: &str = \"embedded\";\n\
         pub const UNIVERSE_ROOT_PATH: &str = {:?};\n\
         pub const EMBEDDED_UNIVERSE_NODES: &[UniverseNodeSpec] = &[\n",
        root.display().to_string()
    );
    let mut lookup = String::from("fn embedded_source(components: &[&str]) -> Option<&'static str> {\n    match components {\n");
    for node in &nodes {
        let kind = if node.package { "ModuleKind::Package" } else { "ModuleKind::Module" };
        let _ = writeln!(
            catalog,
            "    UniverseNodeSpec {{ path: {}, kind: {kind}, children: {} }},",
            quoted(&node.path),
            quoted(&node.children)
        );
        let pattern = format!("[{}]", node.path.iter().map(|part| format!("{part:?}")).collect::<Vec<_>>().join(", "));
        let _ = writeln!(lookup, "        {pattern} => Some(include_str!({:?})),", node.file.display().to_string());
        println!("cargo:rerun-if-changed={}", node.file.display());
    }
    catalog.push_str("];\n");
    let _ = writeln!(
        catalog,
        "pub const EMBEDDED_UNIVERSE_SOURCE_DIGEST: Option<[u8; 32]> = Some({:?});",
        embedded_source_digest(&nodes)
    );
    lookup.push_str("        _ => None,\n    }\n}\n");
    fs::write(out, format!("{catalog}\n{lookup}")).expect("write universe catalog");
}
