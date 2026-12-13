use telos_compiler_artifact::digest::{ArtifactDigest, DOMAIN_METADATA, DOMAIN_MODULE_WORLD, DOMAIN_QUERY_IMAGE, DOMAIN_SEMANTIC_WORLD};
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::section::SectionKind;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct CompilerSectionDigests {
    interface: ArtifactDigest,
    semantic: ArtifactDigest,
    query: ArtifactDigest,
    metadata: ArtifactDigest,
}

impl CompilerSectionDigests {
    fn compute(module: &[u8], semantic: &[u8], query: &[u8], metadata: &[u8]) -> Self {
        Self {
            interface: ArtifactDigest::digest_domain(DOMAIN_MODULE_WORLD, module),
            semantic: ArtifactDigest::digest_domain(DOMAIN_SEMANTIC_WORLD, semantic),
            query: ArtifactDigest::digest_domain(DOMAIN_QUERY_IMAGE, query),
            metadata: ArtifactDigest::digest_domain(DOMAIN_METADATA, metadata),
        }
    }
}

    #[test]
    #[ignore = "explicit debug qualification of redundant compiler-domain hashing"]
    fn compiler_section_digest_debug_scale() {
        use std::time::Instant;
        let limits = ValidationLimits::default();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let bytes = std::fs::read(root.join("artifacts/universe.telosc")).unwrap();
        let view = TeloscContainerView::parse(&bytes, &limits).unwrap();
        let module = view.require_section(SectionKind::ModuleWorld).unwrap();
        let semantic = view.require_section(SectionKind::SemanticWorld).unwrap();
        let query = view.require_section(SectionKind::QueryImage).unwrap();
        let metadata = view.require_section(SectionKind::Metadata).unwrap();
        let size = module.len() + semantic.len() + query.len() + metadata.len();
        let run = |repeat: bool| {
            let start = Instant::now();
            let d = std::hint::black_box(CompilerSectionDigests::compute(module, semantic, query, metadata));
            let h = if repeat { std::hint::black_box(CompilerSectionDigests::compute(module, semantic, query, metadata)) } else { std::hint::black_box(d) };
            assert_eq!(d, h);
            (h, start.elapsed().as_secs_f64() * 1000.0)
        };
        let mut samples = Vec::new();
        for i in 0..7 {
            let (a, b) = if i % 2 == 0 { (run(true), run(false)) } else { let b = run(false); (run(true), b) };
            assert_eq!(a.0, b.0);
            samples.push((a.1, b.1));
        }
        eprintln!("compiler-domain digest calls=8/4 bytes={}/{} baseline/candidate ms={samples:?}", size * 2, size);
    }

