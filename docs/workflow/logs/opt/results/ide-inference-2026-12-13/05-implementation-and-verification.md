# Interactive edit implementation and verification

13 December 2026 · `perf/compiler-optimization` · `2419e4ca65` with local changes

This record covers the latency experiment in [the interactive plan](02-interactive-plan.md).
All previous compiler campaign records remain as they were. The intervention
has two independently measurable parts.

## Shorten the wait before analysis starts

The LSP worker now waits up to 12 ms for additional revisions of a single
open document after a snapshot exists. Repeated edits update the queued
text within that interval. They cannot restart the interval indefinitely.
A changed work set or shutdown ends this wait. The old background interval
of 150 ms still applies when a mixed batch starts. Initial and full rebuilds
keep their immediate path. This scheduling policy does not bound the time
spent in an existing solve or workspace scan.

The backend moves its owned syntax tree into the queue. The scanner passes
on the shared tree it already has. Document storage and parsing still do
work for each incoming revision.

A cancellation from a superseding epoch or shutdown increments the
cancellation counter and follows the stale-batch path. The original server
also sent the client an infrastructure error for normal typing bursts.
Genuine failures still report errors. The server continues to require a
matching source snapshot before it serves semantic hints.

## Preserve an unchanged semantic product

The [sampled loop](03-semantic-profile.md) reaches the existing signature
provenance refresh in `telos-semantic/src/db/mod.rs`. The new fast path
uses the existing checks for a ready local product, the sole matching
contract edge, product fingerprint and current contract. It also requires
matching inputs, full signature equality including source spans and return
evidence, equal diagnostics and a shared last known good product.

On a match, the normal reuse validator advances the revision. The database
keeps the existing product and avoids cloning the old signature to project
spans, journaling replacements in both product maps and writing matching
values back. The provider still constructs the incoming signature and
computes its fingerprints. Changed observations retain the existing
refresh and recomputation rules. No query edge or inferred type comes
from a second cache.

## What was tested

| Target | Result | Behavior exercised |
|---|---|---|
| [Semantic integration](evidence/semantic-focused.txt) | 4 passed | Retain the exact product across a revision. Replace it for changed return validation. Preserve source movement, unaffected methods and signature invalidation. |
| [LSP worker](evidence/worker-focused.txt) | 4 passed | Block an in-flight revision, supersede it and observe one discard, one publication and no error. Check stale and failed scans and responsive requests. |
| [Hint integration](evidence/hints-focused.txt) | 6 passed | Move a binding, change its inferred type and revert. Check annotations, uncertain types and consistency with completion. |

Two further gates passed after formatting. The
[status tests](evidence/status-focused.txt) covered session changes
and the return to Ready after an edit. The [retained body test](evidence/retained-sibling-focused.txt)
observed work on the independent sibling only on initialization. The
edited method alone ran on change and revert. This last check used
debug instrumentation and supplies no release timing.

The [tested files](evidence/final-inputs.txt) precede rustfmt changes limited
to test code. The [formatted hashes](evidence/formatted-inputs.txt) identify
the resulting files. Pre-existing formatting differences in other parts
of the database file were left alone. The focused results cover the shared
semantic code and the editor. Earlier Archon binaries predate the reuse
change. The previous CLI matrix cannot certify this change.

## Replay

Use the pinned Rust toolchain. Run Cargo commands serially with empty
RUSTFLAGS and RUSTC_WRAPPER and a 32 MiB RUST_MIN_STACK. The tests
used strict Universe checks with TELOS_TEST_FULL_TELOSC_PATH pointing to
the checkout's artifacts/universe.telosc. The stdio driver clears Archon
and Telos environment variables in its server child.

```sh
cargo test --offline -p telos-semantic --test semantic -- \
  unchanged_effective_signature_revalidates impl_body_only_edit_preserves_surface \
  unrelated_class_body_edit_reuses impl_return_annotation_and_member_addition_change \
  --test-threads=1
cargo test --offline -p telos-lsp --lib -- interactive_tests scan_publication_tests \
  construction_initialize_hover_and_inlay --test-threads=1
cargo test --offline -p telos-lsp --test integration -- inlay_hint --test-threads=1
cargo test --offline -p telos-lsp --test analysis_status -- --test-threads=1
cargo test --offline -p telos-core --test core --features perf-observability \
  retained_body_edit_checks_only_the_changed_provider -- --nocapture --test-threads=1
cargo build --offline --release -p telos-lsp --bin telos-lsp
```

Copy the two compiled servers into a private directory as baseline and
candidate. Run the following from the optimization checkout, choosing
a fresh output directory for each pair.

```sh
N=docs/workflow/logs/opt/results/ide-inference-2026-12-13
sh "$N/paired.sh" "$BIN_DIRECTORY" "$OUTPUT_DIRECTORY"
python3 "$N/review.py" "$OUTPUT_DIRECTORY" leaf siblings rational semver
```

The [driver](hints.py) writes each sample exactly once. The
[review](review.py) requires matching workspace inventories, edit contents,
labels, process status and binary hashes. The [pairing script](paired.sh)
uses baseline, candidate, candidate, baseline order. The first queue-only
comparison predates the addition of Semver. That record has three fixtures.
