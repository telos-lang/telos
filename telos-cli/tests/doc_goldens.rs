//! Byte-for-byte goldens for the single-document `telos doc` formats.
//!
//! The site generator (ARTF004, `SITE-I8`) must not change `human`,
//! `markdown`, `json`, or `html`. These goldens pin them from both documentation
//! sources: resolved package sources (retention `all`) and a compiled artifact
//! read source-free (retention `public`). Set `UPDATE_GOLDENS=1` to rewrite them.

use telos_compiler_artifact::limits::ValidationLimits;
use telos_core::modules::canonical_artifact::{build_full_universe_telosc, write_full_universe_telosc};
use telos_core::modules::canonical_universe::canonical_universe_program;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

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

const FORMATS: [(&str, &str); 4] = [("human", "txt"), ("markdown", "md"), ("json", "json"), ("html", "html")];

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/goldens/doc")
}

fn check_golden(name: &str, actual: &str) {
    let file = golden_dir().join(name);
    if std::env::var_os("UPDATE_GOLDENS").is_some() {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&file).unwrap_or_else(|error| panic!("{}: {error} (run with UPDATE_GOLDENS=1)", file.display()));
    assert_eq!(actual, expected, "golden {name} changed");
}

#[test]
fn single_document_formats_are_pinned_for_source_and_artifact() {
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

    let rendered = scratch.path().join("rendered");
    for (format, extension) in FORMATS {
        let mut args = vec!["doc", "--format", format, "--output", path(&rendered), "source"];
        args.extend(input);
        assert_eq!(telos(&args), 0, "source {format}");
        check_golden(
            &format!("counter-source.{extension}"),
            &std::fs::read_to_string(rendered.join(format!("documentation.{extension}"))).unwrap(),
        );
    }

    let artifact = scratch.path().join("counting.telosc");
    let state = scratch.path().join("counting-state");
    let mut compile = vec!["compile", "--output", path(&artifact), "--state", path(&state)];
    compile.extend(input);
    assert_eq!(telos(&compile), 0, "compile");
    for (format, extension) in FORMATS {
        assert_eq!(
            telos(&["doc", "--format", format, "--output", path(&rendered), "artifact", path(&artifact)]),
            0,
            "artifact {format}"
        );
        let text = std::fs::read_to_string(rendered.join(format!("documentation.{extension}"))).unwrap();
        // The rendering names the artifact by its (temporary) path; nothing else varies.
        check_golden(&format!("counter-artifact.{extension}"), &text.replace(path(&artifact), "<ARTIFACT>"));
    }
}
