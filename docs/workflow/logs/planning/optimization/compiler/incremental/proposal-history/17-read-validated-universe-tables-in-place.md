> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 17 · Read immutable Universe tables without reconstructing every object

Scoped ticket [T0050](../../../../../../tasks/open/opt.artifact.io-and-validation-reuse.md). The acceptance audit records the remaining proposal scope and qualification limits.


**P1 research path for subsecond fresh checks.** Start with a bounded byte-backed reader and an eager validation pass. A new payload or an installed validation attestation requires separate adoption. [14](../../../../../../plans/optimization/compiler/incremental/14-validate-semantic-wire-once.md) and [15](../../../../../../plans/optimization/compiler/incremental/15-share-relocated-query-keys-and-prefixes.md) can proceed with the current format.

## Size and time evidence

I read the local [Universe](../../../../../../../../artifacts/universe.telosc) directory on 2026-12-12. The 42,979,149-byte file had SHA-256 `3574271b8ee55421f75dcf127b86f2518b1771c961280ed87fe771ed266c799e`. These are raw byte counts from the V2 header and seven little-endian directory entries. This inventory establishes layout only. The December 8 timings use different bytes.

| Section | Encoded bytes | Share |
|---|---:|---:|
| Semantic world | 23,062,496 | 53.66% |
| Executable | 6,417,273 | 14.93% |
| Presentation | 5,805,567 | 13.51% |
| Metadata | 4,893,109 | 11.38% |
| Query | 1,595,032 | 3.71% |
| Module world | 1,118,106 | 2.60% |
| Attributes | 86,808 | 0.20% |

The observed query directory label is 4 and the payload starts with 5. Semantic directory and payload both start at version 63 in this file. [Package build_container](../../../../../../../../telos-core/src/modules/package_artifact.rs) uses its own constants. Dispatch through supported decoder policy and bind **both** versions. Do not reinterpret old bytes based on a Rust type suffix or repair unrelated schema drift here.

The historical [warm trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) shows 10.15 ms file read, 50.72 ms container validation, 150.40 ms semantic decode, 282.23 ms validation/import including 86.88 ms analysis import and 30.00 ms formal projection. The [container view](../../../../../../../../telos-compiler-artifact/src/container.rs) already borrows sections. To move hundreds of milliseconds, eliminate decoded object graphs or repeated traversals. Mapping without changing the consumer is a low priority.

## T1 — Observe demand without delaying rejection

Instrument the first and all subsequent reads of imported analyses and formal rows by owning operation. Separate validation reads from ordinary compilation reads. Trace `import_callable_analysis_records`, Tuple observation replay, module static bindings and `import_static_callable_body_records` in [import.rs](../../../../../../../../telos-semantic/src/artifact/import.rs). Include `CanonicalUniverseFormalImage::from_loaded_artifact`, which iterates analyses for executable authority, and the [executable validator](../../../../../../../../telos-core/src/artifact/validate.rs), which looks up callers. Count rows, expressions, bytes, interning effects and allocations. Hold out a full-build lane. If nearly all rows need the native form to validate, keep eager import for them.

## T2 — Prove one row family before changing the payload

Begin with immutable, derived formal lookup rows for admitted callable binding ranges. Keep type/static graph creation, authoritative signatures and proof-bearing syntax eager. During existing bounded decode record checked offsets and ordinal ranges into a pinned, read-only backing. Verify all counts, lengths, arithmetic, depth, text, tags, uniqueness, owner relations and exact section consumption. Compare every lookup, miss and iteration order against the existing materialized table. If a derived answer depends on more than a row, retain the owning validated references. Exclude legacy rows requiring normalization until the original upgrade can produce the same view.

Use an owned byte buffer first. Represent a row as section-relative offset and length, tied to an immutable owner. Decode fixed widths explicitly. No casts to native Rust layouts, serialized pointers, borrowed slices beyond owner lifetime or native IDs on disk. A read-only file descriptor alone cannot prevent in-place modification or truncation. Permit mapping only through a host abstraction proving stable immutable contents for all readers. Keep owned bytes otherwise. Retain old generations until their last reader exits. Charge indexes and caches, bound retained bytes and track page faults.

## T3 — Make validation independent of object construction

Factor the canonical decoder into a row visitor shared by eager materialization and validation. Stream the same owner, type, static, expression, proof and cross-row checks in the same order. Accumulate a compact validated row directory plus required relocation maps in the receiving process. Complete all checks including otherwise unused malformed rows before publication. Eagerly perform every operation that changes identity allocation order, creates a required dependency, consumes a semantic budget or can reject the input. Materialize only pure projections from these verified rows on demand. First implement borrowed access. Add a bounded generation-local memo only for measured repeats. Keep fallible work out of infallible lookup APIs.

For callable analyses, separate validation-time evidence from optional display/lookup structures. An indexed view must still support complete enumeration, static program plan fingerprints, Tuple result checks, executable authority, all required proof and diagnostic attachments and source-free completeness. Start with the full eager snapshot as a shadow oracle. Never publish a partial snapshot as complete. If a representation cannot support the existing reader, retain eager objects or obtain a reviewed API change.

## T4 — Installed representation only after a measured win

If building offsets each load dominates, propose a versioned section owned by the [artifact specification](../../../../../../../spec/compiler/telosc.md). Use fixed-width little-endian offsets into canonical portable records and sorted stable-owner keys. Verify bijection with the underlying row stream, range disjointness where required and canonical order. Rebuild secondary indexes from validated rows. Preserve old readers through separately selected compatible artifacts. No raw TypeStore, SemanticDb, native class or heap image. No parallel serialization of semantic authority in package state.

A future prevalidated installation would require an independently authenticated producer and validator identity, exact entire byte sequence, validation contract and limits, native catalog and revocation policy. The current loader has no such shortcut. Even with one, the receiver owns fresh relocation, scoped prefix checks and compatibility. Until that contract exists, perform full validation on every new compiler process. Resident reuse belongs to [01](../../../../../../plans/optimization/compiler/incremental/01-retain-exact-check-generations.md).

## G1 — Decision

Compare eager, indexed owned bytes and indexed immutable mapping separately. Use the existing loader allocation census, source-denied checks, forced reads of every row in reverse order, random lookup parity, concurrent readers, cancellation, generation replacement and a corrupt unused final row. Require identical error and budget behavior, deterministic identity allocation and no later discovery of invalidity. Measure first use, complete command, peak and steady memory, faults and teardown under both file-cache states. Include immediate full build and many distinct imports. Reject work merely shifted past the loader timer. Advance one family at a time under the [shared gates](../../../../../../plans/optimization/compiler/incremental/evidence-and-latency-budgets.md).


## Current-tree implementation blueprint (2026-12-12)

Treat this as a representation research program, not a loader micro-optimization. Mapping the existing file without changing consumers is explicitly out of scope; prove one immutable row family with owned pinned bytes first.

### Files and symbols

- `telos-core/src/modules/canonical_artifact.rs`
  - Universe loader and formal-image construction
- `telos-compiler-artifact/src/semantic/world.rs`
  - canonical decode/validation
- `telos-semantic/src/artifact/import.rs`
  - eager semantic materialization/import
- `telos-semantic/src/canonical_image.rs`
  - immutable formal/query readers
- executable validator callers that consume formal rows

### T1. Add a demand census before representation changes

Instrument first and subsequent reads of imported semantic/formal families by operation. Separate reads performed solely for validation from reads required later by compilation, query reconstruction, executable validation or reflection.

At minimum census:

- callable analysis rows;
- callable binding/formal ranges;
- static callable body records;
- Tuple observation/static facts;
- module static bindings;
- formal rows traversed by executable authority.

Hold out a full-build lane. If a row family is effectively fully consumed after validation, lazy materialization is unlikely to win for that family.

### T2. Prove one derived immutable family with a validated byte directory

Begin with a pure derived lookup family such as admitted callable binding ranges. Add:

```rust
struct ValidatedRowDirectory {
    bytes: Arc<[u8]>,
    rows: Vec<RowSpan>,
}

#[derive(Clone, Copy)]
struct RowSpan {
    offset: u32,
    len: u32,
}
```

Use `usize`/larger offsets if section limits require them; overflow checks must remain explicit.

The directory is tied to exact immutable owned section bytes. No raw pointers, native Rust layout casts, serialized addresses or native TypeStore IDs are stored.

### T2. Keep validation eager and complete

During the existing bounded decode, validate every row—including rows never later requested—for:

- counts/length arithmetic;
- tags/schema;
- text/owner identity;
- uniqueness/order;
- cross-row references;
- exact section consumption;
- allocation/depth limits.

A corrupt unused final row must still reject the artifact before publication.

The row directory may delay only pure projection/materialization after validity is already established.

### T2. Add borrowed lookup before memoization

Expose a generation-tied read API that decodes the selected validated row from its span and returns a borrowed/temporary portable view. Compare hit, miss and complete iteration order to the eager table.

Only after repeat-read measurements justify it may a bounded generation-local memo cache materialized native projections.

Old generations retain their `Arc<[u8]>` until the last reader exits.

### T3. Factor decode into a shared row visitor

If one-family T2 succeeds, factor canonical semantic decode so eager materialization and byte-backed validation share the same parser/visitor:

```rust
trait SemanticRowVisitor {
    fn visit_row(&mut self, ordinal: u32, row: ValidatedPortableRow<'_>) -> Result<(), ArtifactError>;
}
```

One visitor builds today's eager object graph. Another builds validated row directories plus the minimum relocation/index state.

Do not maintain two independent validators.

### T3. Keep identity-affecting work eager

Any operation that can:

- allocate canonical type/static identities;
- change identity allocation order;
- create required dependencies;
- consume semantic allocation/query budgets;
- reject the artifact;

remains eager before publication.

Lazy materialization is limited to deterministic pure projections from already validated portable facts.

### T4. Consider a new installed format only after measured success

If rebuilding row directories each load dominates, propose a versioned artifact section with fixed-width little-endian offsets and sorted stable-owner keys. This is a separate durable-format decision.

An mmap/read-only file descriptor is not by itself immutable authority. Use owned bytes unless the host storage abstraction can prove the exact byte sequence cannot change for the lifetime of readers.

A future prevalidation attestation is also a separate trust design and does not belong in T1-T3.

### Tests and stop conditions

Compare eager and byte-backed paths with reverse-order full enumeration, random lookup parity, concurrent readers, cancellation, generation replacement, low allocation limits and corruption in an otherwise unused final row.

Require identical first rejection, budget behavior and canonical identity allocation. Measure complete command wall time, first-use latency, RSS and page faults; reject any family that merely shifts eager work into later compiler phases.

Advance one family at a time. Tickets 09, 14 and 15 remain preferred if they remove enough load time without changing the semantic representation.
