# Tickets 03, 08, 09 — debug development qualification

Baseline 2419e4ca6; separate perf/compiler-optimization worktree. Incremental debug target: ~/telos-perf-targets/archon-perf-observability-debug. No release builds or changes to const-data. Results are targeted development evidence, not release certification. Raw logs in this directory are from the initial implementations (ticket 08 had additional enumeration changes afterwards).

## Results

| Operation | Scale | Scan/fresh median (ms) | Indexed/shared median (ms) |
|---|---:|---:|---:|
| Native context construction | 1 | 8.148292 | 7.469417 |
| Native context construction | 32 | 277.860292 | 11.981375 |
| Native context construction | 256 | 2268.984541 | 44.0725 |
| Source body lookup | 16 | 0.656167 | 0.009834 |
| Source body lookup | 64 | 26.040208 | 0.047875 |
| Source body lookup | 256 | 2243.843750 | 0.205375 |
| Portable shell evidence refresh | 64 | 0.099791 | 0.078583 |
| Portable shell evidence refresh | 256 | 1.130709 | 0.355250 |
| Portable shell evidence refresh | 1024 | 15.340167 | 1.487208 |
| Portable shell evidence refresh | 4096 | 234.049458 | 6.899083 |
| Real Universe structural fingerprint validation | 3870 evidence entries, 8742 roots | 111.453500 | 33.296542 |

Native and portable benchmarks use five alternating pairs; source body lookup uses three. Source index timings exclude construction: entire candidate shard setup at 256 functions was 14.874333 ms. At 1024 only shard setup (47.202793 ms) was measured. Native timing includes context construction but not actual conformance checking. Machine had concurrent tuple work; timings are development evidence, not controlled quiet-host certification. The real Universe artifact SHA-256 is 3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e. Its 42,979,149 bytes decoded successfully; regenerated query image was byte-for-byte identical.

## Tests and constraints

- Ticket 03: binder replay, incomplete authority, static-definition availability invalidation, distinct store forks.
- Ticket 08: indexed/scanned selection across generations, duplicate ordinals, exact impl-member selection, module-function completeness. Production enumeration uses the batch canonical ID builder in additional class, completeness and advisory paths.
- Ticket 09: three differential tests pass (exact bytes, hostile missing/ambiguous evidence, first error, foreign deferral, callable identity/nested definition ownership, nominal/alias collision); real artifact and synthetic benchmark pass. Original allocation test and portable fingerprint test passed. Bounded allocation-free index has 8192 module-reference slots and 8192 total row slots, with scan fallback for overflow; no new cumulative heap allocation charges. All 12 locality families of this Universe fit.
- Two old semantic-world round-trip tests fail: legacy V17 truncation fixture and exact V41 schema assertion (current schema 63). Neither failing test invokes query fingerprint validation. No repairs included.
- Baseline semantic library fails to compile because two export_callable_analysis_record calls omit data_semantics. For the focused unit tests only, temporarily supplied None in checked_body_roundtrip.rs in the isolated worktree, restoring original bytes after each build. Do not promote this shim or use it for artifact-export certification. Six focused tests pass after the extra ticket 08 changes. Fresh baseline must be fixed by Stable Tuples implementation before clean qualification.

## Reproduce (from buildable reconciled baseline)

    export CARGO_TARGET_DIR="$HOME/telos-perf-targets/archon-perf-observability-debug"
    cargo test -p telos-compiler-artifact --test round_trip_test indexed_structural_evidence
    cargo test -p telos-compiler-artifact --test round_trip_test indexed_structural_evidence -- --ignored --nocapture
    cargo test -p telos-semantic --lib --features perf-observability source_callable_index_matches
    cargo test -p telos-semantic --lib --features perf-observability scoped_native_dispatch -- --ignored --nocapture
    cargo test -p telos-semantic --lib --features perf-observability source_callable_index_debug_scale -- --ignored --nocapture
    cargo test -p telos-semantic --test semantic-product-request --features perf-observability scoped_native_dispatch_session_work_counts -- --ignored --nocapture
    TELOS_PERF_FRESH_NATIVE_DISPATCH=1 cargo test -p telos-semantic --test semantic-product-request --features perf-observability scoped_native_dispatch_session_work_counts -- --ignored --nocapture

Compare actual session signature-product fingerprints and counts between fresh and shared arms. Remaining: source-index scale including isolated index setup and class members, budget fallback stress, actual CLI/Measure/Ecom checks, full semantic parity and release qualification. Preserve independent implementation changes and raw logs.

## Actual semantic session discriminator (32 trait/conformance pairs)

Both fresh and shared debug arms passed. Local callable-signature product fingerprints were identical (exact comparison of SIGNATURE_PRODUCTS lines). Detailed observability counts:

| Metric | Fresh control | Shared |
|---|---:|---:|
| Full native registrations | 65 | 3 |
| Trait-surface reuse hits | 0 | 31 |
| Conformance reuse hits | 0 | 31 |
| Native construction span sum, ms | 467.581 | 22.253 |
| Session recorder elapsed, ms | 1235.129 | 753.805 |

This is one instrumented pair, not an observer-off latency benchmark. Initial inherent body processing is not exercised by this discriminator. The test lives in semantic-product-request. Exact process log captures are included. Both builds used the temporary compile shim described above, which was restored.
