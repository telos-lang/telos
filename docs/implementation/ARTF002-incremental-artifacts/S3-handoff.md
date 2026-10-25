# Stream S3 Handoff — Universe development loop on the engine

**Date:** 2026-10-25
**From:** Implementer (S3)
**To:** Next Implementer (S4: Semantic warm start)

## Established Interfaces & State

1. **Universe Development Loop**:
   - `telos universe ensure --state <dir> --output <file> [--explain]` is functional and used in `scripts/test.sh` and `scripts/verify.sh`.
   - Default state directory is `packages/universe/.telos` (or configured via `PHALCOM_UNIVERSE_STATE`).
   - Default output projection is `artifacts/universe.telosc` (or configured via `PHALCOM_UNIVERSE_ARTIFACT`).
   - Engine executes 14-step protocol on `packages/universe/.telos`, content-addressing artifacts in `objects/<ab>/<digest>` and referencing them in `generations/<build-key>/manifest` and `current/<profile>`.

2. **Freshness Authorities & Producer Invalidation**:
   - Engine checks `ProducerFingerprints` across families (`frontend`, `semantic`, `lowering`, `container`, `shared`).
   - Consumer freshness in `universe_artifact_store::load_fresh` and `check_universe_artifact_freshness` checks:
     - Artifact container format and limits.
     - `header.source_digest == universe_source_digest()`.
     - Matching generation manifest in state dir has `manifest.producer_fingerprints == telos_producer_fingerprint::PRODUCER`.

3. **Concurrency & Locking**:
   - `PackageStateDir::lock()` guards all build and publish operations via `<state-dir>/lock`.
   - In-process parallel calls serialize cleanly (tested with 16 racing threads in `uic_06`).

4. **Next Slice — S4 (Semantic Warm Start)**:
   - S4 will enable incremental semantic analysis (instead of full cold `build_canonical_universe_program`) when only Universe source files change and producer fingerprints match.
   - Leverages `QueryImageV4` and `SemanticDb` red-green invalidation using previous generation's `.telosc` from `objects/`.
   - Refer to `docs/implementation-spec/incremental-artifacts/05-implementation-plan.md` §Slice 4.
