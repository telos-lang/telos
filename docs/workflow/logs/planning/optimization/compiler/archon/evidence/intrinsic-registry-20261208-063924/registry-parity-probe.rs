use telos_semantic::{canonical_baseline::canonical_universe_semantic_baseline, runtime_intrinsic::RuntimeIntrinsicRegistry};
use telos_native_surface::NATIVE_SURFACE_CATALOG;
use telos_observability::{PerfRecorder, PerfRunMetadata, ObservabilityLevel};
fn main() {
    let expected = std::env::args().nth(1).expect("expected authority");
    let recorder = PerfRecorder::new(PerfRunMetadata::new("registry-parity", ObservabilityLevel::Detailed));
    let guard = recorder.context().install_current_thread();
    let actual = RuntimeIntrinsicRegistry::canonical();
    drop(guard);
    let report = recorder.report();
    let mut found = false;
    for span in &report.spans {
        println!("{:?} {:.3} ms {:?}", span.phase, span.duration_ns as f64 / 1e6, span.tags);
        if let Some(authority) = span.tags.get("authority") {
            assert_eq!(authority, &expected);
            found = true;
        }
    }
    assert!(found);
    let source = telos_modules::UniverseSourceProvider::new().source_digest().unwrap();
    println!("source={source} catalog={:?}", telos_native_surface::catalog_fingerprint());
    let baseline = canonical_universe_semantic_baseline();
    let reference = RuntimeIntrinsicRegistry::from_catalog_and_signatures(&NATIVE_SURFACE_CATALOG, baseline.callable_signatures());
    assert_eq!(actual.iter_callables().collect::<Vec<_>>(), reference.iter_callables().collect::<Vec<_>>());
    for record in NATIVE_SURFACE_CATALOG.iter() {
        assert_eq!(actual.binding_for_native_key(&record.surface.key), reference.binding_for_native_key(&record.surface.key));
    }
    println!("PASS: {} exact callables, all native keys", actual.iter_callables().count());
}
