//! S4 edit matrix for the incremental Universe build (ARTF002 `UIC-02`, `UIC-03`).
//!
//! Each step edits a private copy of the Universe tree, builds it incrementally
//! against a persistent state directory, builds the same tree cold into a second
//! state directory, and requires byte-identical artifacts. The sequence ends by
//! reverting every edit, which must reproduce the first artifact regardless of
//! the history that led there.
//!
//! The matrix needs minutes per step, so it is `#[ignore]`d. Run it with
//! `cargo test -p telos-cli --test universe_edits -- --ignored --nocapture`. It
//! requires a `telos` binary built with live Universe source (the workspace
//! default), because the edited tree is injected through
//! `TELOS_UNIVERSE_LIVE_ROOT`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::section::SectionKind;

/// Environment variable that redirects the live Universe source root.
const LIVE_ROOT_ENV: &str = "TELOS_UNIVERSE_LIVE_ROOT";

const REDUCTION: &str = "math/reduction.telos";
const MATH_PACKAGE: &str = "math/.telos";
const SUM_MESSAGE: &str = "Float sum is outside the finite binary64 range";
const SUM_MESSAGE_EDITED: &str = "Float sum is outside the finite binary64 range.";
const LOG_ADD_EXP_ANCHOR: &str = "  /// Computes stable log-add-exp";
const IDENTITY_METHOD: &str = "  /// Returns the additive identity of stable reductions.\n  Self.identity -> Float { return 0.0 }\n\n";
const EXPOSE_ANCHOR: &str = "expose .complex\n";
const FIXTURE_MODULE: &str =
    "//! Fixture module for the S4 edit matrix.\n\n/// Reports a fixture failure.\nclass NumericalFixtureError is Error {}\n\nexport NumericalFixtureError\n";

/// The result of one `telos universe build` invocation.
struct Built {
    bytes: Vec<u8>,
    digest: ArtifactDigest,
    /// Lines `telos --explain` wrote to stderr.
    explain: String,
}

impl Built {
    /// First explain line, e.g. `universe: Incremental (generation ...)`.
    fn disposition(&self) -> &str {
        self.explain
            .lines()
            .find(|line| line.starts_with("universe: "))
            .expect("explain reports a disposition")
    }

    /// Total of a `queries <label>: <total> ...` explain line.
    fn queries(&self, label: &str) -> usize {
        let prefix = format!("queries {label}: ");
        let line = self
            .explain
            .lines()
            .find(|line| line.starts_with(&prefix))
            .unwrap_or_else(|| panic!("explain lacks `{prefix}`"));
        line[prefix.len()..]
            .split_whitespace()
            .next()
            .and_then(|total| total.parse().ok())
            .expect("numeric query total")
    }
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create tree");
    for entry in std::fs::read_dir(from).expect("read tree") {
        let entry = entry.expect("tree entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("entry type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy source");
        }
    }
}

fn checkout_universe_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../packages/universe/src")
        .canonicalize()
        .expect("checkout Universe source")
}

/// Artifact path `telos universe build` writes for `label`.
fn artifact_path(work: &Path, label: &str) -> PathBuf {
    work.join(format!("{label}.telosc"))
}

/// Runs `telos universe build` over `root` without judging its outcome.
fn run_build(root: &Path, work: &Path, label: &str, fresh: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_telos"));
    command
        .args(["universe", "build", "--explain", "--state"])
        .arg(work.join(format!("{label}-state")))
        .arg("--output")
        .arg(artifact_path(work, label))
        .env(LIVE_ROOT_ENV, root)
        .env_remove("TELOS_UNIVERSE_ARTIFACT");
    if fresh {
        command.arg("--fresh");
    }
    command.output().expect("run telos")
}

/// Runs `telos universe build` over `root`, writing artifact and state under `work`.
fn build(root: &Path, work: &Path, label: &str, fresh: bool) -> Built {
    let started = std::time::Instant::now();
    let result = run_build(root, work, label, fresh);
    let explain = String::from_utf8_lossy(&result.stderr).into_owned();
    assert!(result.status.success(), "{label} build failed:\n{explain}");
    eprintln!("[{label}] {:?}\n{explain}", started.elapsed());
    let bytes = std::fs::read(artifact_path(work, label)).expect("read artifact");
    let digest = ArtifactDigest::digest(&bytes);
    Built { bytes, digest, explain }
}

fn edit(root: &Path, file: &str, change: impl FnOnce(String) -> String) {
    let path = root.join(file);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    std::fs::write(&path, change(text)).expect("write edited source");
}

fn replace_once(text: String, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "anchor `{from}` must occur exactly once");
    text.replacen(from, to, 1)
}

fn first_difference(left: &[u8], right: &[u8]) -> String {
    match left.iter().zip(right).position(|(left, right)| left != right) {
        Some(index) => format!("byte {}: {:02x} != {:02x}", index, left[index], right[index]),
        None if left.len() != right.len() => format!("length boundary at byte {} ({} != {})", left.len().min(right.len()), left.len(), right.len()),
        None => "none".into(),
    }
}

fn artifact_diagnostics(label: &str, built: &Built) -> String {
    let limits = ValidationLimits::default();
    let view = TeloscContainerView::parse(&built.bytes, &limits).unwrap_or_else(|error| panic!("{label} artifact no longer parses: {error}"));
    let mut report = format!(
        "{label}: digest={} length={}\nexplain:\n{}\nsections: name | length | digest\n",
        built.digest,
        built.bytes.len(),
        built.explain
    );
    for kind in [
        SectionKind::ModuleWorld,
        SectionKind::SemanticWorld,
        SectionKind::QueryImage,
        SectionKind::Metadata,
        SectionKind::Presentation,
        SectionKind::Executable,
    ] {
        match view.require_section(kind) {
            Ok(bytes) => report.push_str(&format!("{kind:?} | {} | {}\n", bytes.len(), ArtifactDigest::digest(bytes))),
            Err(error) => report.push_str(&format!("{kind:?} | missing: {error}\n")),
        }
    }
    report
}

/// Builds `root` incrementally and cold, requiring identical bytes.
/// Whether the test binary was built to read the live Universe tree; `--version`
/// reports this as `Universe: live`.
fn binary_reads_live_universe() -> bool {
    let version = Command::new(env!("CARGO_BIN_EXE_telos")).arg("--version").output().expect("run telos");
    String::from_utf8_lossy(&version.stdout).to_ascii_lowercase().contains("universe: live")
}

fn step(root: &Path, work: &Path, label: &str) -> Built {
    let warm = build(root, work, "incremental", false);
    let cold = build(root, work, &format!("cold-{label}"), true);
    if warm.bytes != cold.bytes {
        let cold_repeat_label = format!("cold-{label}-repeat");
        let cold_repeat = build(root, work, &cold_repeat_label, true);
        let classification = if cold.bytes == cold_repeat.bytes {
            "cold builds agree; warm artifact differs, indicating an incremental product mismatch"
        } else {
            "cold builds differ, indicating nondeterministic publication or serialization"
        };
        panic!(
            "{label}: {classification}\nfirst differing warm/cold byte: {}\n\n{}\n{}\n{}",
            first_difference(&warm.bytes, &cold.bytes),
            artifact_diagnostics("warm", &warm),
            artifact_diagnostics("cold A", &cold),
            artifact_diagnostics("cold B", &cold_repeat),
        );
    }
    warm
}

#[test]
#[ignore = "builds the Universe cold and incrementally at every step; takes tens of minutes"]
fn universe_edit_matrix_matches_cold_builds() {
    if !binary_reads_live_universe() {
        eprintln!("skipped: telos was not built with TELOS_UNIVERSE_SOURCE=live");
        return;
    }
    let scratch = tempfile::tempdir().expect("scratch");
    let root = scratch.path().join("src");
    copy_tree(&checkout_universe_root(), &root);
    let work = scratch.path();

    let base = step(&root, work, "base");
    assert!(base.disposition().starts_with("universe: Cold"), "first build is cold: {}", base.disposition());
    let base_bytes = base.bytes;

    // Body-only edit: no interface or retirement effects.
    edit(&root, REDUCTION, |text| replace_once(text, SUM_MESSAGE, SUM_MESSAGE_EDITED));
    let body = step(&root, work, "body");
    assert!(body.disposition().starts_with("universe: Incremental"), "{}", body.disposition());
    assert_eq!(body.queries("retired"), 0, "a body edit retires nothing");
    assert!(body.queries("recomputed") > 0, "the edited body must be recomputed");

    // Public interface edit: a new method on an existing class.
    edit(&root, REDUCTION, |text| {
        replace_once(text, LOG_ADD_EXP_ANCHOR, &format!("{IDENTITY_METHOD}{LOG_ADD_EXP_ANCHOR}"))
    });
    let interface = step(&root, work, "interface");
    assert!(interface.disposition().starts_with("universe: Incremental"), "{}", interface.disposition());
    assert!(
        interface.queries("recomputed") >= body.queries("recomputed"),
        "an interface edit does at least a body edit's work"
    );

    // Module addition.
    std::fs::write(root.join("math/extra.telos"), FIXTURE_MODULE).expect("write fixture module");
    edit(&root, MATH_PACKAGE, |text| {
        replace_once(text, EXPOSE_ANCHOR, &format!("{EXPOSE_ANCHOR}expose .extra\n"))
    });
    let added = step(&root, work, "add");
    assert!(added.disposition().starts_with("universe: Incremental"), "{}", added.disposition());

    // Module rename.
    std::fs::rename(root.join("math/extra.telos"), root.join("math/extra_errors.telos")).expect("rename fixture module");
    edit(&root, MATH_PACKAGE, |text| replace_once(text, "expose .extra\n", "expose .extra_errors\n"));
    let renamed = step(&root, work, "rename");
    assert!(renamed.disposition().starts_with("universe: Incremental"), "{}", renamed.disposition());

    // Module deletion retires the module's products.
    std::fs::remove_file(root.join("math/extra_errors.telos")).expect("delete fixture module");
    edit(&root, MATH_PACKAGE, |text| replace_once(text, "expose .extra_errors\n", ""));
    let deleted = step(&root, work, "delete");
    assert!(deleted.disposition().starts_with("universe: Incremental"), "{}", deleted.disposition());
    assert!(deleted.queries("retired") > 0, "deleting a module retires its products");

    // History independence: undoing both remaining edits reproduces the first artifact.
    edit(&root, REDUCTION, |text| replace_once(text, IDENTITY_METHOD, ""));
    edit(&root, REDUCTION, |text| replace_once(text, SUM_MESSAGE_EDITED, SUM_MESSAGE));
    let reverted = step(&root, work, "revert");
    assert!(reverted.bytes == base_bytes, "reverting every edit must reproduce the base artifact");
}

/// Diagnostic package manifest and the expose line the regression toggles.
const DIAGNOSTIC_PACKAGE: &str = "diagnostic/.telos";
const TYPE_ERROR_EXPOSE: &str = "expose .type_error\n";

/// Regression: a manifest-only edit (exposing an existing module) resumed the
/// prior generation with binders whose value classifiers the artifact had
/// dropped. Recomputed generic headers (`Responds<Sel: Selector>`) then minted
/// replacement binders while retained products kept the originals, and the
/// candidate failed referential validation with `OwnerMismatch`.
#[test]
#[ignore = "builds the Universe three times; takes several minutes"]
fn manifest_only_expose_edit_matches_cold_build() {
    if !binary_reads_live_universe() {
        eprintln!("skipped: telos was not built with TELOS_UNIVERSE_SOURCE=live");
        return;
    }
    let scratch = tempfile::tempdir().expect("scratch");
    let root = scratch.path().join("src");
    copy_tree(&checkout_universe_root(), &root);
    let work = scratch.path();

    edit(&root, DIAGNOSTIC_PACKAGE, |text| replace_once(text, TYPE_ERROR_EXPOSE, ""));
    let base = build(&root, work, "incremental", false);
    assert!(base.disposition().starts_with("universe: Cold"), "first build is cold: {}", base.disposition());

    edit(&root, DIAGNOSTIC_PACKAGE, |text| {
        replace_once(text, "expose .unimplemented\n", &format!("expose .unimplemented\n{TYPE_ERROR_EXPOSE}"))
    });
    let exposed = step(&root, work, "expose");
    assert!(exposed.disposition().starts_with("universe: Incremental"), "{}", exposed.disposition());
}

const TUPLE: &str = "tuple.telos";
/// A conformance method calling an inaccessible private member of its type.
const INACCESSIBLE_MEMBER: &str = r#"
trait HiddenProbe { probe(_ value: Int) -> Int }
class HiddenTarget { private secret(_ value: Int) -> Int { return value } }
impl HiddenProbe for HiddenTarget { probe(_ value: Int) -> Int { return self.secret(value) } }
"#;
/// A call to the deprecated `Any#toString`, which is only a warning.
const DEPRECATED_CALL: &str = r#"
class DeprecatedProbe { render(_ value: Any) -> String { return value.toString } }
"#;

/// Requires the build to fail, naming the module, code and range of the error.
fn assert_rejects_inaccessible_member(root: &Path, work: &Path, label: &str) {
    let result = run_build(root, work, label, true);
    let stderr = String::from_utf8_lossy(&result.stderr);
    assert!(!result.status.success(), "{label} build must fail:\n{stderr}");
    for expected in ["universe:tuple", "member.inaccessible", "start: "] {
        assert!(stderr.contains(expected), "{label}: `{expected}` missing from:\n{stderr}");
    }
}

/// Regression: the build discarded semantic diagnostics, so broken Universe
/// source produced an artifact that failed only once the affected code ran.
#[test]
#[ignore = "builds the Universe three times; takes several minutes"]
fn semantic_errors_fail_the_build_but_warnings_do_not() {
    if !binary_reads_live_universe() {
        eprintln!("skipped: telos was not built with TELOS_UNIVERSE_SOURCE=live");
        return;
    }
    let scratch = tempfile::tempdir().expect("scratch");
    let root = scratch.path().join("src");
    copy_tree(&checkout_universe_root(), &root);
    let work = scratch.path();

    edit(&root, TUPLE, |text| text + INACCESSIBLE_MEMBER);
    assert_rejects_inaccessible_member(&root, work, "first");
    assert!(!artifact_path(work, "first").exists(), "a rejected build must not write an artifact");

    edit(&root, TUPLE, |text| replace_once(text, INACCESSIBLE_MEMBER, DEPRECATED_CALL));
    let accepted = build(&root, work, "second", true);

    edit(&root, TUPLE, |text| text + INACCESSIBLE_MEMBER);
    assert_rejects_inaccessible_member(&root, work, "second");
    let retained = std::fs::read(artifact_path(work, "second")).expect("read retained artifact");
    assert!(retained == accepted.bytes, "a rejected build must keep the last good artifact");
}

// The storage surface is Universe-internal. Exercise it from a private copy of
// the real source tree rather than publishing test hooks or bypassing access.
#[test]
#[ignore = "requires live Universe source and full source bootstrap"]
fn dense_storage_checked_generic_retention() {
    assert!(binary_reads_live_universe(), "rebuild telos with live Universe source");
    let scratch = tempfile::tempdir().expect("scratch");
    let root = scratch.path().join("src");
    copy_tree(&checkout_universe_root(), &root);
    edit(&root, "collection/.telos", |mut text| {
        text.push_str("\nexpose .dense_storage\n");
        text
    });
    edit(&root, "collection/dense_storage.telos", |mut text| {
        text.push_str(include_str!("fixtures/collection_storage_probe.telos"));
        text
    });
    let project = scratch.path().join("probe");
    let source = project.join("src");
    std::fs::create_dir_all(&source).expect("create probe project");
    std::fs::write(
        project.join("Archon.toml"),
        "[package]\nname = \"storage_probe\"\nnamespace = \"storage_probe\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"storage_probe\"\nentry = \"storage_probe.main\"\n",
    )
    .expect("probe manifest");
    std::fs::write(source.join(".telos"), "expose .main\n").expect("probe package");
    std::fs::write(
        source.join("main.telos"),
        r#"
from universe.collection.dense_storage import verifyStorage()
let result = verifyStorage()
if result != 0 { Error("storage generic retention failed: " + result.toString).raise() }
"#,
    )
    .expect("probe source");
    let result = Command::new(env!("CARGO_BIN_EXE_telos"))
        .args(["dev", "run"])
        .arg(&project)
        .env(LIVE_ROOT_ENV, &root)
        .env_remove("TELOS_UNIVERSE_ARTIFACT")
        .output()
        .expect("run checked storage fixture");
    assert!(
        result.status.success(),
        "storage probe failed:\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
