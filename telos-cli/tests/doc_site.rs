//! `telos doc --format site` end to end: from package source and from a compiled
//! artifact with no source on disk. Most site behaviour is covered in
//! `telos-doc-site` over synthetic sections; this pins the driver wiring.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{build_full_universe_telosc, write_full_universe_telosc};
use telos_core::modules::canonical_universe::canonical_universe_program;

/// The Universe the fixture compiles over; `TELOS_TEST_FULL_TELOSC_PATH` names a reusable copy.
fn universe_path() -> &'static Path {
    static UNIVERSE: OnceLock<(Option<tempfile::TempDir>, PathBuf)> = OnceLock::new();
    &UNIVERSE
        .get_or_init(|| {
            let (directory, path) = match std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH") {
                Some(path) => (None, PathBuf::from(path)),
                None => {
                    let directory = tempfile::tempdir().expect("universe directory");
                    let path = directory.path().join("universe.telosc");
                    (Some(directory), path)
                }
            };
            if !path.is_file() {
                let limits = ValidationLimits::default();
                let program = canonical_universe_program().expect("canonical universe program");
                let built = build_full_universe_telosc(program, &limits).expect("build Universe");
                write_full_universe_telosc(&path, &built).expect("write Universe");
            }
            (directory, path)
        })
        .1
}

fn telos(args: &[&str]) -> u8 {
    telos_cli::execute(std::iter::once("telos").chain(args.iter().copied()).map(OsString::from))
}

fn path(path: &Path) -> &str {
    path.to_str().expect("utf-8 path")
}

const DOCUMENTED_COUNTER: &str = "//! Counting helpers.\n\n/// A counter that starts at a fixed value.\n///\n/// Counts *up* from `start`; see [`Counter#value`].\nclass Counter {\n  mut _n: Int\n\n  /// Creates a counter.\n  ///\n  /// @param n The initial count.\n  init Self(_ n: Int) {\n    _n = n\n  }\n\n  /// Reads the count.\n  ///\n  /// @returns The current count.\n  value -> Int { _n }\n}\n\nexport Counter\n";

/// Every file under `root`, relative and `/`-separated, with its bytes.
fn read_tree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap().path();
            if entry.is_dir() {
                walk(root, &entry, out);
            } else {
                out.insert(
                    entry.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"),
                    std::fs::read(&entry).unwrap(),
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn site_is_generated_from_source_and_from_a_source_free_artifact() {
    let scratch = tempfile::tempdir().expect("scratch");
    let source = scratch.path().join("counting").join("src");
    std::fs::create_dir_all(&source).unwrap();
    for (file, text) in [
        (".telos", "expose .counter\nexpose .main\n"),
        ("counter.telos", DOCUMENTED_COUNTER),
        ("main.telos", "System.print(\"counting\")\n"),
    ] {
        std::fs::write(source.join(file), text).unwrap();
    }
    let input = [
        "--package-root",
        path(&source),
        "--name",
        "counting",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        path(universe_path()),
    ];
    let run = |prefix: &[&str]| {
        let mut args = prefix.to_vec();
        args.extend(input);
        telos(&args)
    };

    // `--format site` names a directory; without one it is a usage error and writes nothing.
    let from_source = scratch.path().join("site-from-source");
    assert_eq!(run(&["doc", "--format", "site", "source"]), 2);
    assert_eq!(run(&["doc", "--format", "site", "--output", path(&from_source), "source"]), 0);
    let tree = read_tree(&from_source);
    for expected in [
        "index.html",
        "diagnostics.html",
        "assets/site.css",
        "modules/counter.html",
        "types/counter.Counter.html",
        ".telosdoc-site",
    ] {
        assert!(tree.contains_key(expected), "{expected} missing from {:?}", tree.keys().collect::<Vec<_>>());
    }
    let declaration = String::from_utf8(tree["types/counter.Counter.html"].clone()).unwrap();
    assert!(declaration.contains("A counter that starts at a fixed value."), "{declaration}");
    assert!(declaration.contains("The initial count."));
    assert!(
        declaration.contains("href=\"../types/counter.Counter.html#callable.instance.value\""),
        "the authored link `Counter#value` resolves to the member anchor: {declaration}"
    );
    assert!(String::from_utf8(tree["index.html"].clone()).unwrap().contains("counting 0.1.0"));
    for body in tree.values() {
        assert!(
            !String::from_utf8_lossy(body).contains(path(scratch.path())),
            "no machine-local path leaks into the site"
        );
    }
    assert_eq!(
        telos(&["doc", "check-site", path(&from_source)]),
        0,
        "the generated site passes its manifest and link check"
    );
    std::fs::write(from_source.join("index.html"), "tampered").expect("tamper generated page");
    assert_eq!(telos(&["doc", "check-site", path(&from_source)]), 1, "a manifest digest mismatch is reported");
    assert_eq!(
        run(&["doc", "--format", "site", "--output", path(&from_source), "source"]),
        0,
        "regeneration repairs the owned page"
    );

    // `--check` alone evaluates diagnostics and writes nothing.
    let unwritten = scratch.path().join("never");
    assert_eq!(run(&["doc", "--check", "--format", "site", "source"]), 0);
    assert!(!unwritten.exists());

    // The same documentation read source-free from the artifact yields the identical site.
    let artifact = scratch.path().join("counting.telosc");
    let state = scratch.path().join("counting-state");
    assert_eq!(
        run(&["compile", "--documentation", "all", "--output", path(&artifact), "--state", path(&state)]),
        0
    );
    std::fs::remove_dir_all(scratch.path().join("counting")).expect("remove package source");
    let from_artifact = scratch.path().join("site-from-artifact");
    assert_eq!(
        telos(&["doc", "--format", "site", "--output", path(&from_artifact), "artifact", path(&artifact)]),
        0
    );
    assert_eq!(read_tree(&from_artifact), tree, "source and artifact sites agree");

    // Regeneration into an owned directory is idempotent; a foreign directory is refused untouched.
    assert_eq!(
        telos(&["doc", "--format", "site", "--output", path(&from_artifact), "artifact", path(&artifact)]),
        0
    );
    assert_eq!(read_tree(&from_artifact), tree);
    let foreign = scratch.path().join("foreign");
    std::fs::create_dir(&foreign).unwrap();
    std::fs::write(foreign.join("notes.txt"), "keep").unwrap();
    assert_eq!(telos(&["doc", "--format", "site", "--output", path(&foreign), "artifact", path(&artifact)]), 2);
    assert_eq!(std::fs::read_to_string(foreign.join("notes.txt")).unwrap(), "keep");
    assert_eq!(std::fs::read_dir(&foreign).unwrap().count(), 1);

    // An artifact without retained documentation still reports status 4, as for every format.
    let bare = scratch.path().join("bare.telosc");
    let bare_source = scratch.path().join("bare").join("src");
    std::fs::create_dir_all(&bare_source).unwrap();
    std::fs::write(bare_source.join(".telos"), "expose .main\n").unwrap();
    std::fs::write(bare_source.join("main.telos"), "System.print(\"x\")\n").unwrap();
    let bare_input = [
        "--package-root",
        path(&bare_source),
        "--name",
        "bare",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        path(universe_path()),
    ];
    let bare_state = scratch.path().join("bare-state");
    let mut compile = vec!["compile", "--documentation", "none", "--output", path(&bare), "--state", path(&bare_state)];
    compile.extend(bare_input);
    assert_eq!(telos(&compile), 0);
    assert_eq!(
        telos(&[
            "doc",
            "--format",
            "site",
            "--output",
            path(&scratch.path().join("bare-site")),
            "artifact",
            path(&bare)
        ]),
        4
    );
}

#[test]
fn bundle_is_projected_from_source_and_web_needs_an_output_directory() {
    let scratch = tempfile::tempdir().expect("scratch");
    let source = scratch.path().join("counting").join("src");
    std::fs::create_dir_all(&source).unwrap();
    for (file, text) in [
        (".telos", "expose .counter\nexpose .main\n"),
        ("counter.telos", DOCUMENTED_COUNTER),
        ("main.telos", "System.print(\"counting\")\n"),
    ] {
        std::fs::write(source.join(file), text).unwrap();
    }
    let input = [
        "--package-root",
        path(&source),
        "--name",
        "counting",
        "--version",
        "0.1.0",
        "--entry",
        "main",
        "--universe",
        path(universe_path()),
    ];
    let run = |prefix: &[&str]| {
        let mut args = prefix.to_vec();
        args.extend(input);
        telos(&args)
    };
    assert_eq!(run(&["doc", "--format", "web", "source"]), 2, "web without --output is a usage error");
    let out = scratch.path().join("bundle");
    assert_eq!(run(&["doc", "--format", "bundle", "--output", path(&out), "source"]), 0);
    let bundle: serde_json::Value = serde_json::from_slice(&std::fs::read(out.join("api-docs.json")).unwrap()).unwrap();
    assert_eq!(bundle["schema"], 2);
    assert_eq!(bundle["package"]["name"], "counting");
    let counter = bundle["symbols"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "counter.Counter")
        .expect("Counter symbol");
    assert_eq!(counter["summary"], "A counter that starts at a fixed value.");
    assert!(
        counter["members"]
            .as_array()
            .unwrap()
            .iter()
            .any(|m| m["name"].as_str().is_some_and(|n| n.contains("value")))
    );
}
