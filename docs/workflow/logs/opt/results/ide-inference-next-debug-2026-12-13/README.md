# IDE inference follow-up — baseline signature work

Date: 2026-12-13. Worktree: compiler-optimization; branch perf/compiler-optimization;
starting HEAD: 74d2755d5. Initial checkout clean. Historical control is the
December 13 release study, not a rebuilt release binary.

## Implemented slices

1. Borrow the baseline signature at the session call site; retain the public Arc
   API as a compatibility wrapper. Remove one deep clone and Arc allocation
   per baseline provider call. All existing hash and validation rules remain.
2. Add detailed-only semantic observability counters and nested baseline traversal
   and bootstrap-provider spans. The counters distinguish traversal hits and
   deferrals from shared provider operations. Provider spans report terminal
   outcomes. The new semantic-product-request regression exercises initial open,
   arithmetic edit, comparison, and revert in the leaf and 64-sibling fixtures.
3. Reuse a retained immutable effective-signature candidate when the complete
   declaration contract (including source and parameter provenance), return
   validation, and inferred return compare equal. Continue to compute portable
   fingerprints, validate current dependencies, and follow existing publication
   rules. The same allocation-free contract equality replaces a projection in
   the database provenance refresh. Changed fields still use the original
   composition path. No new query authority or cache.

## Measured work

Across all six warm revisions (three edits each in two fixtures):

| Operation | Borrow + census control | Retained-candidate implementation |
|---|---:|---:|
| Baseline visits / provider calls | 2194 | 2194 |
| Bootstrap contract projections | 2194 | 2194 |
| Contract input hashes | 2194 | 2194 |
| Contract product hashes | 0 | 0 |
| Effective constructions | 2194 | 0 |
| Retained effective candidates | 0 | 2194 |
| Effective input hashes | 2194 | 2194 |
| Effective product hashes | 2194 | 2194 |
| Successful provenance refreshes | 2194 | 2194 |
| New effective publications | 0 | 0 |

The diagnostic control baseline traversal was approximately 184–194 ms on warm
revisions, of which approximately 173–181 ms was within nested provider spans.
The candidate eliminates constructions, not hashing or the walk. These runs were
not isolated from other compiler activity and include observer overhead; do not
claim a matched wall-clock or release/LSP latency improvement. The control here
already includes slice 1; there is no measured pre-slice-1 latency control.

## Verification

All four planned signature regressions passed with ordinary incremental debug
after slice 1. The census passed with perf-observability. After slice 3, the four
signature regressions and the updated census all passed again with the feature.
The updated census asserts initial construction and zero effective constructions
on these warm revisions. Existing body-only regression includes moved source
provenance and unchanged semantic fingerprints; changed return validation
regression confirms replacement.

Additional reader and cold-parity regressions: test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 2935 filtered out; finished in 129.04s
The cold parity test covers the initial revision plus 15 mutations.
Status: IMPLEMENTED + FOCUSED_TESTED for the three bounded slices; the overall
baseline-signature optimization remains incomplete. Do not infer release
certification from focused tests.

Reproduction environment: existing
~/telos-perf-targets/archon-perf-observability-debug, RUSTFLAGS empty,
CARGO_INCREMENTAL=1, RUSTC_WRAPPER empty, RUST_MIN_STACK=33554432,
TELOS_UNIVERSE_ARTIFACT_STRICT=1, TELOS_TEST_FULL_TELOSC_PATH set to the checkout
artifact. Attempting RUSTC_WRAPPER=sccache with CARGO_INCREMENTAL=1 was rejected
by the installed sccache before compilation. Incremental compilation was
prioritized rather than rebuilding nonincrementally. No release builds run.

```sh
cargo test --offline -p telos-semantic --test semantic-product-request --test semantic --features perf-observability -- baseline_signature_work_census_on_body_edits unchanged_effective_signature_revalidates impl_body_only_edit_preserves_surface unrelated_class_body_edit_reuses impl_return_annotation_and_member_addition_change --nocapture --test-threads=1
```

Raw logs (ignored by Git's *.log rule, intentionally not staged):
01 sccache rejection; 02 ordinary focused tests; 03 pre-candidate census;
04 final candidate focused tests and census; 05 reader/cold parity tests.
Source hashes and evidence checksums accompany this record.

## Continuation result

The borrowed contract view, canonical-baseline fingerprint proof and retained
effective-signature fingerprint reuse are implemented. The warm census now
reports 2194 baseline provider calls, with 2191–2193 proven baseline contracts
and 1–3 source-active contracts taking borrowed hashes. It reports 2194 retained
effective-signature candidates, zero constructions, 2194 reused product
fingerprints and zero new publications. The full results and focused test list
are in [06-continuation-results.md](06-continuation-results.md).

The same test now traces callable-body requests and checker entries. Each warm
edit entered the checker once for the edited method, including the 64-sibling
fixture. Its unchanged siblings still caused 64 session dependency-replay spans
over 1024 edges, taking 2.85–3.18 ms in this diagnostic debug build. This does
not justify a scheduler change by itself. The broader workload still needs an
admission trace before narrowing body work.

## Next implementation step

Continue with the body-invalidation investigation. Trace initial work-set
admission, dependency replay, body reuse failure and actual checker entry for a
larger workload. Keep direct body edits, exact readers, relocations and
convergence retries distinct. Do not narrow the baseline traversal or body
worklist without a complete account of readers and cold-analysis parity.

Still outstanding: phase-specific timing and first mismatch attribution;
broader body admission and reader traces; LSP protocol comparison and VS Code
render measurements; Universe module-identity/runtime-cycle/image-owner
decisions. Do not change the Universe authority or hint publication contract
without the architectural decisions in the existing plan.

No staging, commit, push, release build, or broad workspace suite performed.
