//! In-process release discriminator for the two package-check routes.
//! Run with one of ecom/measure and one of ordinary/retained. Every process
//! starts with an empty package state in a private copy of the fixture.

use archon::build::{ResidentToolchain, RootRequest, StandaloneCheck};
use archon::project_session::open_project_context_with_details;
use archon::target::select_build_target;
use std::fs;
use std::path::Path;
use std::time::Instant;
use telos_core::toolchain::{BuildAction, CheckDisposition};

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).unwrap();
    for entry in fs::read_dir(source).unwrap() {
        let entry = entry.unwrap();
        let path = destination.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &path);
        } else {
            assert!(entry.file_type().unwrap().is_file());
            fs::copy(entry.path(), path).unwrap();
        }
    }
}

fn main() {
    std::thread::Builder::new().stack_size(32 << 20).spawn(run).unwrap().join().unwrap();
}

fn run() {
    use CheckDisposition::{Exact, Initialized, Updated};

    let mut args = std::env::args().skip(1);
    let package = args.next().expect("ecom or measure");
    let mode = args.next().expect("ordinary or retained");
    assert!(matches!(mode.as_str(), "ordinary" | "retained"));
    let rounds = args.next().map_or(1, |s| s.parse::<usize>().unwrap());
    assert!((1..=20).contains(&rounds));
    let (project, file, before, after) = match package.as_str() {
        "ecom" => ("examples/ecom", "manufacturing.telos", "units.units <= 0", "units.units < 1"),
        "measure" => ("packages/measure", "exact/rational.telos", "if a < 0", "if a <= 0"),
        _ => panic!("unknown fixture"),
    };
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let root = scratch.path();
    for dir in ["examples/ecom", "packages/measure", "packages/universe", "packages/hypothesis"] {
        let dest = root.join(dir);
        copy_tree(&repo.join(dir).join("src"), &dest.join("src"));
        fs::copy(repo.join(dir).join("Archon.toml"), dest.join("Archon.toml")).unwrap();
    }
    let tool = root.join("toolchain");
    fs::create_dir_all(tool.join("artifacts")).unwrap();
    for name in ["toolchain.toml", "artifacts/universe.telosc"] {
        fs::copy(repo.join(name), tool.join(name)).unwrap();
    }
    let manifest = root.join(project).join("Archon.toml");
    let output = root.join("target");
    let source = root.join(project).join("src").join(file);
    let original = fs::read_to_string(&source).unwrap();
    let edited = original.replacen(before, after, 1);
    assert_ne!(original, edited);
    let start = Instant::now();
    let resident = (mode == "retained").then(|| ResidentToolchain::load(&tool).unwrap());
    let mut owner = resident
        .as_ref()
        .map(|toolchain| StandaloneCheck::new(toolchain, manifest.clone(), output.clone()));
    println!("setup {}", start.elapsed().as_nanos());
    let mut check = |step: &str, expected| {
        let start = Instant::now();
        let disposition = if let Some(owner) = &mut owner {
            Some(owner.check(None).unwrap())
        } else {
            let context = open_project_context_with_details(Some(&manifest), Some(&tool), Some(&output), None, false, true).unwrap();
            let target = select_build_target(context.manifest(), None).unwrap();
            context
                .builder()
                .run(&RootRequest {
                    action: BuildAction::Check,
                    target,
                })
                .unwrap();
            None
        };
        let ns = start.elapsed().as_nanos();
        assert!(!output.exists());
        if let Some(actual) = disposition {
            assert_eq!(actual, expected);
        }
        println!("{step} {ns} {disposition:?}");
    };
    check("first", Initialized);
    for _ in 0..rounds {
        check("exact", Exact);
        fs::write(&source, &edited).unwrap();
        check("edit", Updated);
        check("edited-exact", Exact);
        fs::write(&source, &original).unwrap();
        check("revert", Updated);
    }
    let start = Instant::now();
    drop(owner);
    drop(resident);
    println!("teardown {}", start.elapsed().as_nanos());
}
