//! Verification tests for the incremental state directory and engine (IC-01, IC-11, IC-16..IC-19).

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_core::incremental::{BuildError, BuildRequest, ColdCause, Disposition, FailPoint, IncrementalBuilder, PackageStateDir, set_failpoint};
use telos_producer_fingerprint::{PRODUCER, ProducerFamily};

/// Lays out a package the way real packages are: sources (including the `.telos` package-root
/// source file) under `src/`, and the package-local state directory beside them at
/// `<package>/.telos/`. Returns the source root, the state directory, and the projection path.
fn setup_test_package(temp_dir: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let package_dir = temp_dir.join("my_package");
    let pkg_root = package_dir.join("src");
    let state_dir = package_dir.join(".telos");
    let projection = temp_dir.join("output.telosc");

    fs::create_dir_all(&pkg_root).unwrap();
    fs::write(pkg_root.join(".telos"), "expose .main\n").unwrap();
    fs::write(pkg_root.join("main.telos"), "class Main { static run() {} }\n").unwrap();

    (pkg_root, state_dir, projection)
}

fn dummy_compiler(req: &BuildRequest<'_>, _staging_dir: &Path) -> Result<Vec<u8>, String> {
    // Generate deterministic dummy artifact bytes based on package name and source files
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"TELOSART");
    bytes.extend_from_slice(req.package_name.as_bytes());
    if let Ok(src) = fs::read(req.package_root.join("main.telos")) {
        bytes.extend_from_slice(&src);
    }
    Ok(bytes)
}

#[test]
fn engine_stage_selection_and_corrupt_object_recovery() {
    use telos_core::incremental::CompiledArtifact;
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());
    let builder = IncrementalBuilder::new();
    let mut request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".into(),
        package_namespace: None,
        package_version: "0.1.0".into(),
        profile: "debug".into(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };
    let provenance = ArtifactDigest([0x33; 32]);
    let initial = builder
        .build_with_incremental_compiler(&request, |req, staging, prior| -> Result<_, String> {
            assert!(prior.is_none());
            Ok(CompiledArtifact {
                bytes: dummy_compiler(req, staging)?,
                source_digest: Some(provenance),
                ..CompiledArtifact::default()
            })
        })
        .unwrap();
    let unchanged = builder
        .build_with_incremental_compiler(&request, |_, _, _| -> Result<_, String> { panic!("unchanged inputs must not compile") })
        .unwrap();
    assert_eq!(
        unchanged.disposition,
        Disposition::Unchanged,
        "producer provenance can differ from scanner digest"
    );
    assert_eq!(unchanged.generation, initial.generation);
    fs::write(pkg_root.join("main.telos"), "class Main { static edited() {} }\n").unwrap();
    let failed = builder.build_with_incremental_compiler(&request, |_, _, _| {
        Err::<telos_core::incremental::CompiledArtifact, String>("source failure".into())
    });
    assert!(matches!(failed, Err(BuildError::Compilation(_))));
    let incremental = builder
        .build_with_incremental_compiler(&request, |req, staging, prior| -> Result<_, String> {
            let prior = prior.expect("source update retains a compatible prior");
            assert_eq!(prior.disposition, Disposition::Incremental);
            assert_eq!(prior.manifest.source_digest, provenance);
            Ok(CompiledArtifact {
                bytes: dummy_compiler(req, staging)?,
                ..CompiledArtifact::default()
            })
        })
        .unwrap();
    assert_eq!(incremental.disposition, Disposition::Incremental);
    assert_eq!(incremental.stats.sources_changed, 1, "failed scans do not consume committed source changes");
    let mut producers = PRODUCER;
    producers.lowering = ArtifactDigest([0x44; 32]);
    request.producer_override = Some(producers);
    let relowered = builder
        .build_with_incremental_compiler(&request, |req, staging, prior| -> Result<_, String> {
            assert_eq!(prior.unwrap().disposition, Disposition::Relowered);
            Ok(CompiledArtifact {
                bytes: dummy_compiler(req, staging)?,
                ..CompiledArtifact::default()
            })
        })
        .unwrap();
    assert_eq!(relowered.disposition, Disposition::Relowered);
    producers.container = ArtifactDigest([0x55; 32]);
    request.producer_override = Some(producers);
    let reassembled = builder
        .build_with_incremental_compiler(&request, |req, staging, prior| -> Result<_, String> {
            assert_eq!(prior.unwrap().disposition, Disposition::Reassembled);
            Ok(CompiledArtifact {
                bytes: dummy_compiler(req, staging)?,
                ..CompiledArtifact::default()
            })
        })
        .unwrap();
    assert_eq!(reassembled.disposition, Disposition::Reassembled);
    let state = PackageStateDir::open(&state_dir).unwrap();
    let object = state.object_path(&reassembled.artifact_digest);
    fs::write(&object, b"corrupt").unwrap();
    let recovered = builder
        .build_with_incremental_compiler(&request, |req, staging, prior| -> Result<_, String> {
            assert!(prior.is_none(), "corrupt bytes are never offered as reusable products");
            Ok(CompiledArtifact {
                bytes: dummy_compiler(req, staging)?,
                ..CompiledArtifact::default()
            })
        })
        .unwrap();
    assert!(matches!(recovered.disposition, Disposition::Cold(ColdCause::WarmStartRejected(_))));
    assert_eq!(
        ArtifactDigest::digest(&fs::read(object).unwrap()),
        recovered.artifact_digest,
        "same-address corrupt object was replaced"
    );
}

#[test]
fn incremental_builder_preserves_typed_compilation_errors() {
    #[derive(Debug, PartialEq)]
    struct SentinelError(u32);

    impl fmt::Display for SentinelError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "sentinel {}", self.0)
        }
    }

    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".into(),
        package_namespace: None,
        package_version: "0.1.0".into(),
        profile: "debug".into(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };
    let result = IncrementalBuilder::new().build_with_incremental_compiler(&request, |_, _, _| Err(SentinelError(42)));
    assert!(matches!(result, Err(BuildError::Compilation(SentinelError(42)))));
}

/// IC-01: unchanged build -> Unchanged; no write (mtime/inode unchanged).
#[test]
fn ic_01_unchanged_build() {
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());

    let builder = IncrementalBuilder::new();
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".to_string(),
        package_namespace: None,
        package_version: "0.1.0".to_string(),
        profile: "debug".to_string(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };

    // First build: Cold(no-state)
    let report1 = builder.build_with_compiler(&request, dummy_compiler).expect("initial build succeeds");
    assert!(matches!(report1.disposition, Disposition::Cold(ColdCause::NoState)));
    assert!(projection.exists());

    let meta1 = fs::metadata(&projection).unwrap();
    let mtime1 = meta1.modified().unwrap();

    // Second build without any edits
    let report2 = builder.build_with_compiler(&request, dummy_compiler).expect("second build succeeds");
    assert_eq!(report2.disposition, Disposition::Unchanged);
    assert_eq!(report1.generation, report2.generation);
    assert_eq!(report1.artifact_digest, report2.artifact_digest);
    assert!(!report2.stats.artifact_written);

    let meta2 = fs::metadata(&projection).unwrap();
    let mtime2 = meta2.modified().unwrap();
    assert_eq!(mtime1, mtime2, "projection must not be touched on Unchanged");
}

#[test]
fn same_stat_overwrite_invalidates_check_and_build() {
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());
    let builder = IncrementalBuilder::new();
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".into(),
        package_namespace: None,
        package_version: "0.1.0".into(),
        profile: "debug".into(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };
    let path = pkg_root.join("main.telos");
    let file = fs::OpenOptions::new().write(true).open(&path).unwrap();
    let timestamp = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
    file.set_modified(timestamp).unwrap();
    let original = fs::read_to_string(&path).unwrap();
    let first = builder.build_with_compiler(&request, dummy_compiler).unwrap();
    let changed = original.replace("run", "new");
    assert_ne!(original, changed);
    assert_eq!(original.len(), changed.len());
    fs::write(&path, &changed).unwrap();
    file.set_modified(timestamp).unwrap();
    assert!(!builder.probe_semantic_freshness(&request, |_, _| Ok(())).unwrap());
    let second = builder.build_with_compiler(&request, dummy_compiler).unwrap();
    assert_ne!(first.generation, second.generation);
    assert!(fs::read(&projection).unwrap().ends_with(changed.as_bytes()));
    fs::write(&path, &original).unwrap();
    file.set_modified(timestamp).unwrap();
    let reverted = builder.build_with_compiler(&request, dummy_compiler).unwrap();
    assert_eq!(first.generation, reverted.generation);
    assert_eq!(first.artifact_digest, reverted.artifact_digest);
}

#[test]
fn unchanged_healthy_source_index_is_not_rewritten() {
    use telos_core::incremental::state::SourceStatIndex;

    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());
    let builder = IncrementalBuilder::new();
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".into(),
        package_namespace: None,
        package_version: "0.1.0".into(),
        profile: "debug".into(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };

    let _first = builder.build_with_compiler(&request, dummy_compiler).unwrap();
    let index_path = state_dir.join("sources.idx");
    let (_, healthy) = SourceStatIndex::load_with_health(&index_path).unwrap();
    assert!(healthy);
    let before = fs::metadata(&index_path).unwrap();
    #[cfg(unix)]
    let before_ino = {
        use std::os::unix::fs::MetadataExt;
        before.ino()
    };
    let before_mtime = before.modified().unwrap();

    // Second unchanged build must not rename/rewrite `sources.idx`.
    let second = builder.build_with_compiler(&request, dummy_compiler).unwrap();
    assert!(!second.stats.artifact_written);
    let after = fs::metadata(&index_path).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(after.ino(), before_ino, "unchanged healthy sources.idx must not be replaced");
    }
    assert_eq!(after.modified().unwrap(), before_mtime, "unchanged healthy sources.idx mtime must not advance");

    // Trailing malformed bytes must be reported unhealthy and healed on next scan.
    let mut corrupted = fs::read(&index_path).unwrap();
    corrupted.extend_from_slice(&[0xDE, 0xAD]);
    fs::write(&index_path, &corrupted).unwrap();
    let (_, corrupted_healthy) = SourceStatIndex::load_with_health(&index_path).unwrap();
    assert!(!corrupted_healthy);
    let _third = builder.build_with_compiler(&request, dummy_compiler).unwrap();
    let (_, healed_healthy) = SourceStatIndex::load_with_health(&index_path).unwrap();
    assert!(healed_healthy);

    // Bad magic and missing files are unhealthy.
    let missing = temp.path().join("missing.idx");
    assert!(!SourceStatIndex::load_with_health(&missing).unwrap().1);
    let bad_magic = temp.path().join("bad_magic.idx");
    fs::write(&bad_magic, b"NOTVALID01234567").unwrap();
    assert!(!SourceStatIndex::load_with_health(&bad_magic).unwrap().1);
}

/// IC-11: semantic producer fingerprint changed -> Cold(producer:semantic).
#[test]
fn ic_11_semantic_producer_changed() {
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());

    let builder = IncrementalBuilder::new();
    let request1 = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".to_string(),
        package_namespace: None,
        package_version: "0.1.0".to_string(),
        profile: "debug".to_string(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };

    let report1 = builder.build_with_compiler(&request1, dummy_compiler).expect("initial build succeeds");
    assert!(matches!(report1.disposition, Disposition::Cold(ColdCause::NoState)));

    // Override semantic producer fingerprint
    let mut modified_producers = PRODUCER;
    modified_producers.semantic = ArtifactDigest([0xAA; 32]);

    let request2 = BuildRequest {
        producer_override: Some(modified_producers),
        ..request1
    };

    let report2 = builder
        .build_with_compiler(&request2, dummy_compiler)
        .expect("rebuild with changed producer succeeds");
    assert_eq!(report2.disposition, Disposition::Cold(ColdCause::Producer(ProducerFamily::Semantic)));
    assert_ne!(report1.generation, report2.generation);
}

/// IC-16: crash injected before commit point (each step 6..10).
#[test]
fn ic_16_crash_before_commit_retains_previous_generation() {
    let failpoints = [
        FailPoint::BeforeBuild,
        FailPoint::AfterBuild,
        FailPoint::AfterEncode,
        FailPoint::AfterValidate,
        FailPoint::BeforeCommit,
    ];

    for failpoint in failpoints {
        let temp = tempfile::tempdir().unwrap();
        let (pkg_root, state_dir, projection) = setup_test_package(temp.path());

        let builder = IncrementalBuilder::new();
        let request = BuildRequest {
            package_root: &pkg_root,
            package_name: "my_package".to_string(),
            package_namespace: None,
            package_version: "0.1.0".to_string(),
            profile: "debug".to_string(),
            state_dir: &state_dir,
            projection: Some(&projection),
            dependencies: &[],
            force_cold: false,
            producer_override: None,
        };

        // Initial green build
        let report1 = builder.build_with_compiler(&request, dummy_compiler).expect("initial build succeeds");
        let initial_proj_bytes = fs::read(&projection).unwrap();

        // Inject failpoint and modify a source file
        fs::write(pkg_root.join("main.telos"), "class Main { static run() { let x = 1; } }\n").unwrap();
        set_failpoint(Some(failpoint));

        let result = builder.build_with_compiler(&request, dummy_compiler);
        assert!(
            matches!(result, Err(BuildError::InjectedCrash(_))),
            "must fail with injected crash at {failpoint:?}"
        );

        // Verify previous generation is still current
        let state = PackageStateDir::open(&state_dir).unwrap();
        let current = state.read_current("debug").expect("current generation exists");
        assert_eq!(
            current, report1.generation,
            "previous generation must remain current after crash at {failpoint:?}"
        );

        // Verify projection is unchanged
        let proj_bytes = fs::read(&projection).unwrap();
        assert_eq!(proj_bytes, initial_proj_bytes, "projection must remain unchanged after crash at {failpoint:?}");

        // Staging directory must be cleaned up on next open
        let staging_dir = state_dir.join("staging");
        let leftover = fs::read_dir(staging_dir).unwrap().count();
        assert_eq!(leftover, 0, "staging must be empty after cleanup on open");
    }
}

/// IC-17: crash after commit point, before projection -> next run re-projects without recompile.
#[test]
fn ic_17_crash_after_commit_before_projection() {
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());

    let builder = IncrementalBuilder::new();
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".to_string(),
        package_namespace: None,
        package_version: "0.1.0".to_string(),
        profile: "debug".to_string(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };

    let report1 = builder.build_with_compiler(&request, dummy_compiler).expect("initial build succeeds");

    // Modify source and inject failpoint before projection
    fs::write(pkg_root.join("main.telos"), "class Main { static modified() {} }\n").unwrap();
    set_failpoint(Some(FailPoint::BeforeProjection));

    let crash_result = builder.build_with_compiler(&request, dummy_compiler);
    assert!(matches!(crash_result, Err(BuildError::InjectedCrash(FailPoint::BeforeProjection))));

    // Commit point already passed, so new generation is current!
    let state = PackageStateDir::open(&state_dir).unwrap();
    let current_gen = state.read_current("debug").unwrap();
    assert_ne!(current_gen, report1.generation, "commit point already occurred");

    // Next run without edits and without failpoint
    set_failpoint(None);
    let mut compiler_called = false;
    let report3 = builder
        .build_with_compiler(&request, |req, p| {
            compiler_called = true;
            dummy_compiler(req, p)
        })
        .expect("recovery build succeeds");

    assert_eq!(
        report3.disposition,
        Disposition::Unchanged,
        "recovery run must observe current generation is fresh"
    );
    assert!(!compiler_called, "recovery run must re-project without re-compilation");
    assert_eq!(report3.generation, current_gen);

    // Verify projection now matches the new generation's artifact!
    let proj_bytes = fs::read(&projection).unwrap();
    assert_eq!(ArtifactDigest::digest(&proj_bytes), report3.artifact_digest);
}

/// IC-18: two builders race on one package -> one compiles, other observes Unchanged.
#[test]
fn ic_18_concurrent_race_one_generation() {
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());

    let builder = Arc::new(IncrementalBuilder::new());
    let pkg_root = Arc::new(pkg_root);
    let state_dir = Arc::new(state_dir);
    let projection = Arc::new(projection);

    let t1 = {
        let b = Arc::clone(&builder);
        let p = Arc::clone(&pkg_root);
        let s = Arc::clone(&state_dir);
        let o = Arc::clone(&projection);
        std::thread::spawn(move || {
            let req = BuildRequest {
                package_root: &p,
                package_name: "my_package".to_string(),
                package_namespace: None,
                package_version: "0.1.0".to_string(),
                profile: "debug".to_string(),
                state_dir: &s,
                projection: Some(&o),
                dependencies: &[],
                force_cold: false,
                producer_override: None,
            };
            b.build_with_compiler(&req, dummy_compiler).unwrap()
        })
    };

    let t2 = {
        let b = Arc::clone(&builder);
        let p = Arc::clone(&pkg_root);
        let s = Arc::clone(&state_dir);
        let o = Arc::clone(&projection);
        std::thread::spawn(move || {
            let req = BuildRequest {
                package_root: &p,
                package_name: "my_package".to_string(),
                package_namespace: None,
                package_version: "0.1.0".to_string(),
                profile: "debug".to_string(),
                state_dir: &s,
                projection: Some(&o),
                dependencies: &[],
                force_cold: false,
                producer_override: None,
            };
            b.build_with_compiler(&req, dummy_compiler).unwrap()
        })
    };

    let r1 = t1.join().unwrap();
    let r2 = t2.join().unwrap();

    let dispositions = [r1.disposition, r2.disposition];
    let cold_count = dispositions.iter().filter(|d| matches!(d, Disposition::Cold(_))).count();
    let unchanged_count = dispositions.iter().filter(|d| matches!(d, Disposition::Unchanged)).count();

    assert_eq!(cold_count, 1, "exactly one builder must compile");
    assert_eq!(unchanged_count, 1, "competing builder must observe Unchanged");
    assert_eq!(r1.generation, r2.generation, "both must resolve the same generation");
}

/// IC-19: SCHEMA bumped -> Cold(schema); old state discarded.
#[test]
fn ic_19_schema_bump_discards_old_state() {
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());

    let builder = IncrementalBuilder::new();
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".to_string(),
        package_namespace: None,
        package_version: "0.1.0".to_string(),
        profile: "debug".to_string(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };

    let report1 = builder.build_with_compiler(&request, dummy_compiler).expect("initial build succeeds");
    assert!(matches!(report1.disposition, Disposition::Cold(ColdCause::NoState)));

    // Manually corrupt / bump SCHEMA file to an incompatible version
    fs::write(state_dir.join("SCHEMA"), "999\n").unwrap();

    // Rebuild
    let report2 = builder
        .build_with_compiler(&request, dummy_compiler)
        .expect("rebuild after schema bump succeeds");
    // Since schema was bumped, state was discarded and rebuilt cold
    assert!(
        matches!(report2.disposition, Disposition::Cold(ColdCause::NoState | ColdCause::Schema)),
        "disposition must be cold after schema reset"
    );

    // Verify SCHEMA file was reset to current version
    let schema_text = fs::read_to_string(state_dir.join("SCHEMA")).unwrap();
    assert_eq!(schema_text.trim(), "1");
}

/// UIC-01: ensure twice, no edit -> second is Unchanged.
#[test]
fn uic_01_ensure_twice_no_edit_is_unchanged() {
    let state_dir = telos_core::modules::universe_artifact_store::configured_universe_state_path();
    let output = telos_core::modules::universe_artifact_store::configured_universe_artifact_path().expect("TELOS_UNIVERSE_ARTIFACT is set");

    let report1 = telos_core::modules::universe_artifact_store::ensure_universe_artifact(&state_dir, &output, false).expect("first ensure succeeds");
    assert!(
        matches!(report1.disposition, Disposition::Cold(_) | Disposition::Unchanged),
        "first ensure must be cold or unchanged"
    );

    let meta1 = fs::metadata(&output).unwrap();
    let mtime1 = meta1.modified().unwrap();

    let report2 = telos_core::modules::universe_artifact_store::ensure_universe_artifact(&state_dir, &output, false).expect("second ensure succeeds");
    assert_eq!(report2.disposition, Disposition::Unchanged);
    assert_eq!(report1.generation, report2.generation);
    assert_eq!(report1.artifact_digest, report2.artifact_digest);
    assert!(!report2.stats.artifact_written);

    let meta2 = fs::metadata(&output).unwrap();
    let mtime2 = meta2.modified().unwrap();
    assert_eq!(mtime1, mtime2, "projection must not be touched on Unchanged");
}

/// UIC-06: 16 concurrent consumer processes on a stale artifact, non-strict -> exactly one build; all load one generation.
#[test]
fn uic_06_concurrent_consumers_stale_artifact() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());

    let compile_count = Arc::new(AtomicUsize::new(0));
    let barrier = Arc::new(std::sync::Barrier::new(16));
    let mut handles = Vec::new();

    for _ in 0..16 {
        let b = Arc::clone(&barrier);
        let c = Arc::clone(&compile_count);
        let r = pkg_root.clone();
        let s = state_dir.clone();
        let p = projection.clone();

        handles.push(std::thread::spawn(move || {
            b.wait();
            let builder = IncrementalBuilder::new();
            let req = BuildRequest {
                package_root: &r,
                package_name: "my_package".to_string(),
                package_namespace: None,
                package_version: "0.1.0".to_string(),
                profile: "debug".to_string(),
                state_dir: &s,
                projection: Some(&p),
                dependencies: &[],
                force_cold: false,
                producer_override: None,
            };
            builder
                .build_with_compiler(&req, |request, staging| {
                    c.fetch_add(1, Ordering::SeqCst);
                    dummy_compiler(request, staging)
                })
                .unwrap()
        }));
    }

    let reports: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(compile_count.load(Ordering::SeqCst), 1, "exactly one build must execute");

    let first_gen = reports[0].generation;
    for report in &reports {
        assert_eq!(report.generation, first_gen, "all 16 consumers must resolve the same generation");
    }

    let cold_count = reports.iter().filter(|r| matches!(r.disposition, Disposition::Cold(_))).count();
    let unchanged_count = reports.iter().filter(|r| matches!(r.disposition, Disposition::Unchanged)).count();
    assert_eq!(cold_count, 1, "one thread must get cold disposition");
    assert_eq!(unchanged_count, 15, "15 threads must get unchanged disposition");
}

/// UIC-07: failed update (introduce a type error) -> no publication; previous artifact loads.
#[test]
fn uic_07_failed_update_publishes_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());

    let builder = IncrementalBuilder::new();
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".to_string(),
        package_namespace: None,
        package_version: "0.1.0".to_string(),
        profile: "debug".to_string(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };

    // Initial build succeeds
    let _report1 = builder.build_with_compiler(&request, dummy_compiler).expect("initial build succeeds");
    let initial_bytes = fs::read(&projection).unwrap();

    let state = PackageStateDir::open(&state_dir).unwrap();
    let initial_current = state.read_current("debug").unwrap();

    // Now introduce an edit and simulate compilation failure (type error)
    fs::write(pkg_root.join("main.telos"), "class Main { type error syntax }").unwrap();

    let failing_compiler = |_req: &BuildRequest<'_>, _staging: &Path| -> Result<Vec<u8>, String> { Err("type error: invalid type expression".to_string()) };

    let result = builder.build_with_compiler(&request, failing_compiler);
    assert!(result.is_err(), "build must fail on compiler error");
    assert!(matches!(result.unwrap_err(), BuildError::Compilation(_)));

    // Verify current generation is unchanged
    let current_after = state.read_current("debug").unwrap();
    assert_eq!(initial_current, current_after, "current pointer must not move on failure");

    // Verify projection file is unchanged
    let current_bytes = fs::read(&projection).unwrap();
    assert_eq!(initial_bytes, current_bytes, "previous artifact must remain on disk");
}

/// UIC-08: strict consumer on stale artifact -> fails with the `ensure` command in the message.
#[test]
fn uic_08_strict_consumer_fails_with_ensure_command() {
    use telos_core::modules::universe_artifact_store::check_universe_artifact_freshness;

    let temp = tempfile::tempdir().unwrap();
    let state_dir = temp.path().join(".telos");
    let fake_artifact = temp.path().join("universe.telosc");

    // Case 1: missing artifact
    let err = match check_universe_artifact_freshness(&fake_artifact, Some(&state_dir), true) {
        Err(e) => e,
        Ok(_) => panic!("strict check must fail on missing artifact"),
    };
    assert!(
        err.contains("telos universe ensure"),
        "error message must contain the ensure command hint: {err}"
    );

    // Case 2: stale artifact bytes
    fs::write(&fake_artifact, b"stale bytes").unwrap();
    let err2 = match check_universe_artifact_freshness(&fake_artifact, Some(&state_dir), true) {
        Err(e) => e,
        Ok(_) => panic!("strict check must fail on stale artifact"),
    };
    assert!(
        err2.contains("telos universe ensure"),
        "error message must contain the ensure command hint: {err2}"
    );
}

/// ARTF003 S3 (IG-04, IG-06, IG-07): the evidence graph is stored beside the
/// artifact, is offered to the next build only when it validates, and never
/// changes artifact bytes.
#[test]
fn ig_evidence_graph_is_advisory_and_artifact_neutral() {
    use telos_core::incremental::CompiledArtifact;
    use telos_semantic::incremental::IncrementalQueryGraphV1;

    let graph = IncrementalQueryGraphV1::new(PRODUCER.semantic.0, []);
    let graph_bytes = graph.encode();
    fn request_for<'a>(pkg_root: &'a Path, state_dir: &'a Path, projection: &'a Path) -> BuildRequest<'a> {
        BuildRequest {
            package_root: pkg_root,
            package_name: "my_package".into(),
            package_namespace: None,
            package_version: "0.1.0".into(),
            profile: "debug".into(),
            state_dir,
            projection: Some(projection),
            dependencies: &[],
            force_cold: false,
            producer_override: None,
        }
    }
    let builder = IncrementalBuilder::new();

    // IG-07: identical inputs with and without a graph produce identical artifacts.
    let plain_temp = tempfile::tempdir().unwrap();
    let (plain_root, plain_state, plain_projection) = setup_test_package(plain_temp.path());
    let plain = builder
        .build_with_incremental_compiler(
            &request_for(&plain_root, &plain_state, &plain_projection),
            |req, staging, _| -> Result<_, String> {
                Ok(CompiledArtifact {
                    bytes: dummy_compiler(req, staging)?,
                    ..CompiledArtifact::default()
                })
            },
        )
        .unwrap();
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".into(),
        package_namespace: None,
        package_version: "0.1.0".into(),
        profile: "debug".into(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };
    let with_graph = builder
        .build_with_incremental_compiler(&request, |req, staging, _| -> Result<_, String> {
            Ok(CompiledArtifact {
                bytes: dummy_compiler(req, staging)?,
                incremental_graph: Some(graph_bytes.clone()),
                ..CompiledArtifact::default()
            })
        })
        .unwrap();
    assert_eq!(with_graph.artifact_digest, plain.artifact_digest, "IG-07: graph must not alter artifact bytes");
    let state = PackageStateDir::open(&state_dir).unwrap();
    let digest = state
        .read_manifest(&with_graph.generation)
        .unwrap()
        .incremental_graph_digest
        .expect("manifest records the graph");
    assert!(state.query_graph_path(&digest).exists());
    assert!(
        PackageStateDir::open(&plain_state)
            .unwrap()
            .read_manifest(&plain.generation)
            .unwrap()
            .incremental_graph_digest
            .is_none()
    );

    // A valid graph is offered to the next build.
    fs::write(pkg_root.join("main.telos"), "class Main { static edited() {} }\n").unwrap();
    let next = builder
        .build_with_incremental_compiler(&request, |req, staging, prior| -> Result<_, String> {
            assert_eq!(prior.expect("compatible prior").incremental_graph, Some(&graph), "valid graph is offered");
            Ok(CompiledArtifact {
                bytes: dummy_compiler(req, staging)?,
                incremental_graph: Some(graph_bytes.clone()),
                ..CompiledArtifact::default()
            })
        })
        .unwrap();

    // IG-04: a corrupted graph object is withheld; the build still succeeds.
    let digest = state.read_manifest(&next.generation).unwrap().incremental_graph_digest.unwrap();
    fs::write(state.query_graph_path(&digest), b"corrupt").unwrap();
    fs::write(pkg_root.join("main.telos"), "class Main { static again() {} }\n").unwrap();
    let after_corruption = builder
        .build_with_incremental_compiler(&request, |req, staging, prior| -> Result<_, String> {
            assert!(
                prior.expect("artifact prior remains usable").incremental_graph.is_none(),
                "IG-04: corrupt graph withheld"
            );
            Ok(CompiledArtifact {
                bytes: dummy_compiler(req, staging)?,
                incremental_graph: Some(graph_bytes.clone()),
                ..CompiledArtifact::default()
            })
        })
        .unwrap();
    assert_eq!(after_corruption.disposition, Disposition::Incremental);

    // IG-06: a missing graph object is withheld; the build still succeeds.
    let digest = state.read_manifest(&after_corruption.generation).unwrap().incremental_graph_digest.unwrap();
    fs::remove_file(state.query_graph_path(&digest)).unwrap();
    fs::write(pkg_root.join("main.telos"), "class Main { static last() {} }\n").unwrap();
    let after_missing = builder
        .build_with_incremental_compiler(&request, |req, staging, prior| -> Result<_, String> {
            assert!(
                prior.expect("artifact prior remains usable").incremental_graph.is_none(),
                "IG-06: missing graph withheld"
            );
            Ok(CompiledArtifact {
                bytes: dummy_compiler(req, staging)?,
                ..CompiledArtifact::default()
            })
        })
        .unwrap();
    assert_eq!(after_missing.disposition, Disposition::Incremental);
}

#[test]
fn semantic_freshness_probe_respects_producer_families_and_admission() {
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());
    let builder = IncrementalBuilder::new();
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".into(),
        package_namespace: None,
        package_version: "0.1.0".into(),
        profile: "debug".into(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };

    // No prior state -> miss.
    assert!(!builder.probe_semantic_freshness(&request, |_, _| Ok(())).unwrap());

    // Build initial artifact.
    let report = builder.build_with_compiler(&request, dummy_compiler).unwrap();
    assert_eq!(report.disposition, Disposition::Cold(ColdCause::NoState));

    // Exact match -> hit, returning the validator's typed authority.
    assert!(builder.probe_semantic_freshness(&request, |_, _| Ok(())).unwrap());
    use telos_core::incremental::SemanticPrior;
    assert!(matches!(
        builder.probe_semantic_prior(&request, |_, _| Ok(42u32)).unwrap(),
        SemanticPrior::Fresh(42)
    ));

    // Admission failure -> miss (fail closed).
    assert!(!builder.probe_semantic_freshness(&request, |_, _| Err("rejected".into())).unwrap());

    // Lowering or container producer change -> still a semantic hit when admitted.
    let mut lowering_changed = telos_producer_fingerprint::PRODUCER;
    lowering_changed.lowering.0[0] ^= 0xFF;
    lowering_changed.container.0[0] ^= 0xFF;
    let mut lowering_req = request.clone();
    lowering_req.producer_override = Some(lowering_changed);
    assert!(builder.probe_semantic_freshness(&lowering_req, |_, _| Ok(())).unwrap());

    // Frontend, semantic, or shared producer change -> miss.
    for mutate in [0usize, 1, 2] {
        let mut fps = telos_producer_fingerprint::PRODUCER;
        match mutate {
            0 => fps.frontend.0[0] ^= 0xFF,
            1 => fps.semantic.0[0] ^= 0xFF,
            _ => fps.shared.0[0] ^= 0xFF,
        }
        let mut bad_req = request.clone();
        bad_req.producer_override = Some(fps);
        assert!(!builder.probe_semantic_freshness(&bad_req, |_, _| Ok(())).unwrap());
    }

    // Source edit -> miss; revert -> hit.
    let orig = fs::read_to_string(pkg_root.join("main.telos")).unwrap();
    fs::write(
        pkg_root.join("main.telos"),
        "class Main { static changed() {} }
",
    )
    .unwrap();
    assert!(!builder.probe_semantic_freshness(&request, |_, _| Ok(())).unwrap());
    assert!(matches!(
        builder.probe_semantic_prior(&request, |_, _| Ok(42u32)).unwrap(),
        SemanticPrior::ChangedSources(42)
    ));
    assert!(matches!(
        builder.probe_semantic_prior(&request, |_, _| Err::<u32, _>("rejected".into())).unwrap(),
        SemanticPrior::Unavailable
    ));
    let mut different_dependencies = request.clone();
    let deps = [telos_core::incremental::ResolvedDependencyArtifact {
        name: "changed".into(),
        artifact_digest: ArtifactDigest([1; 32]),
        interface_digest: ArtifactDigest([2; 32]),
    }];
    different_dependencies.dependencies = &deps;
    assert!(matches!(
        builder
            .probe_semantic_prior(&different_dependencies, |_, _| -> Result<u32, String> {
                panic!("changed dependencies must not be admitted as a prior")
            })
            .unwrap(),
        SemanticPrior::Unavailable
    ));
    fs::write(pkg_root.join("main.telos"), orig).unwrap();
    assert!(builder.probe_semantic_freshness(&request, |_, _| Ok(())).unwrap());

    // Corrupt prior object -> miss.
    let state = PackageStateDir::open(&state_dir).unwrap();
    fs::write(state.object_path(&report.artifact_digest), b"corrupt").unwrap();
    assert!(!builder.probe_semantic_freshness(&request, |_, _| Ok(())).unwrap());
}

#[test]
fn dependency_change_classification_is_not_semantic_authority() {
    use telos_core::incremental::manifest::DependencyManifestEntry;
    use telos_core::incremental::{DependencyChange, ResolvedDependencyArtifact, classify_dependency_changes};
    let old = vec![
        DependencyManifestEntry {
            name: "dep@1".into(),
            artifact_digest: ArtifactDigest([1; 32]),
            interface_digest: ArtifactDigest([2; 32]),
        },
        DependencyManifestEntry {
            name: "@universe".into(),
            artifact_digest: ArtifactDigest([3; 32]),
            interface_digest: ArtifactDigest([4; 32]),
        },
    ];
    let mut new = old
        .iter()
        .map(|d| ResolvedDependencyArtifact {
            name: d.name.clone(),
            artifact_digest: d.artifact_digest,
            interface_digest: d.interface_digest,
        })
        .collect::<Vec<_>>();
    new.reverse();
    assert_eq!(classify_dependency_changes(&old, &new), DependencyChange::Exact);
    new[1].artifact_digest = ArtifactDigest([5; 32]);
    assert_eq!(classify_dependency_changes(&old, &new), DependencyChange::SameModuleWorld);
    new[1].interface_digest = ArtifactDigest([6; 32]);
    assert_eq!(classify_dependency_changes(&old, &new), DependencyChange::InterfaceOrTopologyChanged);
    new[1].interface_digest = old[0].interface_digest;
    new[0].artifact_digest = ArtifactDigest([7; 32]);
    assert_eq!(classify_dependency_changes(&old, &new), DependencyChange::InterfaceOrTopologyChanged);
    new.pop();
    assert_eq!(classify_dependency_changes(&old, &new), DependencyChange::InterfaceOrTopologyChanged);
}

/// Historical lookup is only enabled for the typed validated build path.
fn validated_dummy_build(
    builder: &IncrementalBuilder,
    request: &BuildRequest<'_>,
    compile: impl FnOnce(
        &BuildRequest<'_>,
        &Path,
        Option<&telos_core::incremental::PriorBuild<'_, ()>>,
    ) -> Result<telos_core::incremental::CompiledArtifact, String>,
    validate: impl FnMut(&telos_core::incremental::GenerationManifest, &[u8]) -> Result<(), String>,
) -> Result<telos_core::incremental::BuildReport, BuildError<String>> {
    builder.build_with_typed_validated_incremental_compiler(request, compile, validate, |_, _| Ok(()))
}

fn compile_history_dummy(
    request: &BuildRequest<'_>,
    staging: &Path,
    _: Option<&telos_core::incremental::PriorBuild<'_, ()>>,
) -> Result<telos_core::incremental::CompiledArtifact, String> {
    Ok(telos_core::incremental::CompiledArtifact {
        bytes: dummy_compiler(request, staging)?,
        ..Default::default()
    })
}

#[test]
fn historical_generation_restore_is_exact_validated_and_transactional() {
    let temp = tempfile::tempdir().unwrap();
    let (pkg_root, state_dir, projection) = setup_test_package(temp.path());
    let builder = IncrementalBuilder::new();
    let request = BuildRequest {
        package_root: &pkg_root,
        package_name: "my_package".into(),
        package_namespace: None,
        package_version: "0.1.0".into(),
        profile: "debug".into(),
        state_dir: &state_dir,
        projection: Some(&projection),
        dependencies: &[],
        force_cold: false,
        producer_override: None,
    };
    let path = pkg_root.join("main.telos");
    let original = fs::read(&path).unwrap();
    let a = validated_dummy_build(&builder, &request, compile_history_dummy, |_, _| Ok(())).unwrap();
    let original_bytes = fs::read(&projection).unwrap();
    fs::write(&path, b"class Main { static changed() {} }").unwrap();
    let b = validated_dummy_build(&builder, &request, compile_history_dummy, |_, _| Ok(())).unwrap();
    let edited_bytes = fs::read(&projection).unwrap();
    assert_ne!(a.generation, b.generation);
    fs::write(&path, &original).unwrap();
    let state = PackageStateDir::open(&state_dir).unwrap();
    let mut admitted = 0;
    let mut validate = |manifest: &telos_core::incremental::GenerationManifest, bytes: &[u8]| {
        assert_eq!(manifest.build_key, a.generation);
        assert_eq!(bytes, original_bytes);
        admitted += 1;
        Ok(())
    };
    let no_compile = |_: &BuildRequest<'_>,
                      _: &Path,
                      _: Option<&telos_core::incremental::PriorBuild<'_, ()>>|
     -> Result<telos_core::incremental::CompiledArtifact, String> { panic!("exact history must not compile") };
    set_failpoint(Some(FailPoint::BeforeCommit));
    assert!(matches!(
        validated_dummy_build(&builder, &request, no_compile, &mut validate),
        Err(BuildError::InjectedCrash(FailPoint::BeforeCommit))
    ));
    assert_eq!(state.read_current("debug"), Some(b.generation));
    assert_eq!(fs::read(&projection).unwrap(), edited_bytes);
    set_failpoint(Some(FailPoint::AfterCommitBeforeProjection));
    assert!(matches!(
        validated_dummy_build(&builder, &request, no_compile, &mut validate),
        Err(BuildError::InjectedCrash(FailPoint::AfterCommitBeforeProjection))
    ));
    assert_eq!(state.read_current("debug"), Some(a.generation));
    assert_eq!(fs::read(&projection).unwrap(), edited_bytes);
    let recovered = validated_dummy_build(&builder, &request, no_compile, &mut validate).unwrap();
    assert_eq!(recovered.disposition, Disposition::Unchanged);
    assert_eq!(fs::read(&projection).unwrap(), original_bytes);
    fs::write(&path, b"class Main { static changed() {} }").unwrap();
    let restored_b = validated_dummy_build(&builder, &request, no_compile, |manifest, _| {
        assert_eq!(manifest.build_key, b.generation);
        Ok(())
    })
    .unwrap();
    assert_eq!(restored_b.disposition, Disposition::Restored);
    fs::write(&path, &original).unwrap();
    let restored = validated_dummy_build(&builder, &request, no_compile, &mut validate).unwrap();
    assert_eq!(restored.disposition, Disposition::Restored);
    assert_eq!(restored.generation, a.generation);
    assert_eq!(restored.artifact_digest, a.artifact_digest);
    assert!(!restored.stats.artifact_written);
    assert!(restored.stats.queries_recomputed.is_empty());
    assert_eq!(restored.stats.executable_modules_rebuilt, 0);
    assert_eq!(fs::read(&projection).unwrap(), original_bytes);
    assert_eq!(admitted, 4);
}

#[test]
fn historical_generation_rejection_preserves_warm_start() {
    use telos_core::incremental::ResolvedDependencyArtifact;
    // Each case has independent A and B generations.
    for failure in ["missing", "corrupt", "admission", "manifest", "dependency", "producer", "gc", "forced"] {
        let temp = tempfile::tempdir().unwrap();
        let (pkg_root, state_dir, projection) = setup_test_package(temp.path());
        let builder = IncrementalBuilder::new();
        let deps = [ResolvedDependencyArtifact {
            name: "dep".into(),
            artifact_digest: ArtifactDigest([1; 32]),
            interface_digest: ArtifactDigest([2; 32]),
        }];
        let mut request = BuildRequest {
            package_root: &pkg_root,
            package_name: "my_package".into(),
            package_namespace: None,
            package_version: "0.1.0".into(),
            profile: "debug".into(),
            state_dir: &state_dir,
            projection: Some(&projection),
            dependencies: &deps,
            force_cold: false,
            producer_override: None,
        };
        let path = pkg_root.join("main.telos");
        let original = fs::read(&path).unwrap();
        let a = validated_dummy_build(&builder, &request, compile_history_dummy, |_, _| Ok(())).unwrap();
        fs::write(&path, b"class Main { static changed() {} }").unwrap();
        let b = validated_dummy_build(&builder, &request, compile_history_dummy, |_, _| Ok(())).unwrap();
        let state = PackageStateDir::open(&state_dir).unwrap();
        let manifest = state.read_manifest(&a.generation).unwrap();
        match failure {
            "missing" => fs::remove_file(state.object_path(&a.artifact_digest)).unwrap(),
            "corrupt" => fs::write(state.object_path(&a.artifact_digest), b"corrupt").unwrap(),
            "manifest" => {
                let mut invalid = manifest;
                invalid.package_version = "wrong".into();
                state.write_manifest(&invalid).unwrap();
            }
            "dependency" => {
                let mut invalid = manifest;
                invalid.dependencies[0].artifact_digest = ArtifactDigest([3; 32]);
                state.write_manifest(&invalid).unwrap();
            }
            "producer" => {
                let mut invalid = manifest;
                invalid.producer_fingerprints.lowering.0[0] ^= 1;
                state.write_manifest(&invalid).unwrap();
            }
            "gc" => {
                let _lock = state.lock().unwrap();
                state.collect_garbage(0).unwrap();
            }
            "forced" => request.force_cold = true,
            "admission" => {}
            _ => unreachable!(),
        }
        fs::write(&path, &original).unwrap();
        let mut validations = Vec::new();
        let mut compiled = false;
        let report = validated_dummy_build(
            &builder,
            &request,
            |req, staging, prior| {
                compiled = true;
                if failure == "forced" {
                    assert!(prior.is_none());
                } else {
                    assert_eq!(prior.unwrap().manifest.build_key, b.generation, "{failure}");
                }
                compile_history_dummy(req, staging, prior)
            },
            |manifest, _| {
                validations.push(manifest.build_key);
                if manifest.build_key == a.generation {
                    assert_eq!(failure, "admission");
                    return Err("ordinary admission rejected history".into());
                }
                assert_eq!(manifest.build_key, b.generation);
                Ok(())
            },
        )
        .unwrap();
        assert!(compiled, "{failure}");
        assert_eq!(report.generation, a.generation, "{failure}");
        assert_eq!(report.artifact_digest, a.artifact_digest, "{failure}");
        assert_eq!(
            report.disposition,
            if failure == "forced" {
                Disposition::Cold(ColdCause::Forced)
            } else {
                Disposition::Incremental
            },
            "{failure}"
        );
        let expected = match failure {
            "admission" => vec![a.generation, b.generation],
            "forced" => vec![],
            _ => vec![b.generation],
        };
        assert_eq!(validations, expected, "{failure}");
    }
}
