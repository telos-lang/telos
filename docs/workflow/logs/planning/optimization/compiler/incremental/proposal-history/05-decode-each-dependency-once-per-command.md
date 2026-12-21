> Historical proposal retained from the 2026-12-12 planning snapshot. The [current disposition](../../../../../../plans/optimization/compiler/incremental/05-decode-each-dependency-once-per-command.md) governs remaining work. Relative Markdown links have been adjusted for this location.

# 05 · Share validated portable dependency records across plans

**Priority P1 for fresh-process checks, cold and warm.** Keep one immutable portable decode per distinct byte sequence and compatible validation contract during a command. Perform native composition under each receiving graph.

## Counted repetition

I grouped `artifact.admission.decode` by reported artifact digest in the [pinned cold](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) and [warm](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-warm-01.json) Ecom checks.

| Artifact | Cold calls | Warm calls |
|---|---:|---:|
| testkit | 4 | 3 |
| hypothesis | 2 | 2 |
| measure | 2 | 2 |

After the first occurrence of each digest, about 151.6 ms cold and 128.0 ms warm remain in decode spans. Confirm byte equality before treating these as hits. The 831/755 ms admission totals also contain mandatory per-graph work. On a chain of N dependencies the warm pattern of admitting each prefix plus the final closure can visit N(N+1)/2 + N artifact instances before any reuse.

`archon/src/build.rs::freeze` reads the projected file to recover its digest. `telos-core/src/toolchain/execute.rs::realize_graph` reads and parses artifact paths per plan. `modules/package_executable.rs::DependencyArtifactSet` shares bytes within a realized graph, but `admit_package_set_with_target` calls `StagedTeloscCompilerWire::decode` for every blob in each set. In `modules/telosc_compiler_wire.rs` that includes semantic and query decoding, execution-authority checks, references and portable structural fingerprints. ACQ-020 already shares slices inside an admission. ACQ-033 reuses a specific independently admitted prior prefix. Neither provides inter-plan portable sharing.

## Architecture and order

1. Own a bounded transaction in the core toolchain executor for one Archon command. Thread its handle through standalone and scheduler builders, including newly produced objects and validated exact priors. Bind each artifact occurrence to its authorized path, name, version, namespace, plan digest, capabilities and current source authority. Reauthenticate mutable inputs on use. Allow a pinned immutable transport handle where the input contract permits it.
2. Compare full bytes, including padding, or use an authenticated immutable buffer identity. Include decoder and schema policy, all validation limits and any ambient decode inputs in eligibility. A header digest alone cannot establish this equality. Cache successes only. Return immutable owned wire data plus checked section offsets into pinned bytes. Avoid self-referential borrows. Change consuming composition APIs to borrow or use shared immutable fields. A deep clone on hit defeats the design.
3. Preserve the exact cumulative allocation contract. Capture the successful logical charge and any peak child-budget preconditions. Replay equivalent charges transactionally. On uncertain budget equivalence or a tighter remaining allowance, execute the original decoder to preserve the first failure. Bound real resident bytes independently. Never turn an exhausted budget into a valid import.
4. Rerun admission order, duplicate claims, identity scope, prefix catalog, relocation, query authority, executable and private entry validation against each actual receiving set. The [ACQ-020 measurements](../../../../../../plans/optimization/compiler/archon/analysis/artifact-admission-import-attribution.md) show different starting stores for identical package digests. Preserve order. Never key a native snapshot by portable bytes alone.
5. After serial parity, coalesce concurrent identical decodes without holding shared locks across validation. A cancelled producer releases waiters to retry. Use the same transaction for [04](../../../../../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md) where applicable, and count hits after the product split.

## Acceptance

Add a chain, diamond and independent sibling that changes the receiving prefix. Compare cold and shared results, project mapping, relocated references, diagnostics and rejection sequence. Exercise altered padding, truncated sections, mutated projection, equal interface with different content, wrong package, duplicate claims, limits one below the required charge, cancellation and concurrent waiters. Test an invalid member after two successful cached members. No partial publication.

For the warm Ecom shape require three decodes across seven occurrences if full-byte equality and compatible budgets are proven. Report fallback reasons otherwise. Sweep chain depth with fixed artifact size. Count physical decodes, native imports, bytes retained, bytes hashed and peak memory. Require lower end-to-end observer-off release medians beyond paired noise on a dependency-heavy graph. Verify leaf checks remain cheap.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

The cache belongs to one command/toolchain transaction, not global process state. Cache only portable decode results; every receiving package set reruns native composition and scope-sensitive validation.

### Files and symbols

- `telos-core/src/toolchain/execute.rs`
  - command/build execution context
  - `realize_graph`
- `telos-core/src/modules/package_executable.rs`
  - `admit_package_set_with_target`
- `telos-core/src/modules/telosc_compiler_wire.rs`
  - `StagedTeloscCompilerWire::decode`
  - composition APIs
- `archon/src/build.rs` / scheduler call chain to thread the transaction

### 1. Add a command-scoped decode transaction

Introduce:

```rust
struct ArtifactDecodeTransaction {
    entries: BTreeMap<PortableDecodeKey, Arc<DecodedPortableArtifact>>,
    resident_bytes: usize,
    limit: usize,
}

struct PortableDecodeKey {
    bytes_digest: ArtifactDigest,
    bytes_len: usize,
    decoder_policy: DecoderPolicyIdentity,
    limits: ValidationLimitsIdentity,
}
```

The digest is only an index key. Before a cache hit is accepted, prove the exact byte sequence is equal or the two occurrences share an authenticated immutable buffer identity.

A header/package digest alone is insufficient.

### 2. Cache an immutable portable result only

Define a result with no receiving-world/native IDs:

```rust
struct DecodedPortableArtifact {
    wire: StagedTeloscCompilerWireOwned,
    transport: AuthenticatedSectionOffsets,
    charge: DecodeCharge,
    source_bytes: Arc<[u8]>,
}
```

Use actual live owned types where available. Avoid self-referential borrows: section offsets refer into the retained `Arc<[u8]>`.

Change composition/metadata consumers to borrow shared immutable decoded fields rather than deep-cloning on every hit.

### 3. Preserve logical allocation-budget behavior

Capture the decoder's successful logical charge:

```rust
struct DecodeCharge {
    committed_bytes: usize,
    peak_child_requirement: usize,
}
```

On a hit, replay the same charge transactionally against the receiving command's current budget.

If the remaining allowance is too small, if child-boundary equivalence is uncertain, or if policy/limits differ, run the original decoder from the current pristine budget instead of treating the cached object as free.

A cached decode must not convert a historical `AllocationBudget` failure into success.

### 4. Rerun receiving-set validation and composition

After portable reuse, still perform in actual admission order:

- duplicate package claims;
- project/namespace/version authority;
- prefix catalog registration;
- stable-to-native relocation;
- query authority;
- executable capability checks;
- private-entry validation;
- proof/external-owner validation.

Do not cache a composed semantic base by package digest alone.

### 5. Thread one transaction through the whole Archon command

Create the transaction at the core executor boundary and pass it through dependency builds, standalone root realization and workspace scheduling.

When a dependency artifact is newly produced during the command, insert its exact published bytes into the same transaction after successful validation so later plans can reuse its portable decode.

Bound resident bytes separately from logical budget replay. Eviction is permitted; a miss simply decodes again.

### 6. Add concurrent coalescing only after serial parity

After the serial cache is proven, optionally add:

```rust
enum DecodeEntry {
    Ready(Arc<DecodedPortableArtifact>),
    Decoding(DecodeWaitHandle),
}
```

One producer decodes identical bytes while waiters sleep without holding the cache lock. Cancellation or failure removes the in-progress entry and wakes waiters to retry/fail according to normal ordering.

Do not make coalescing a prerequisite for the first delivery.

### Tests

Cover:

- identical digest and identical bytes;
- same header digest but altered padding/full bytes;
- truncated section;
- changed validation limits;
- allocation budget exactly sufficient and one byte short;
- same artifact in different receiving prefixes;
- wrong package claim;
- duplicate claim;
- invalid member after earlier cached successes;
- cancellation;
- concurrent waiters after the serial implementation lands.

### Completion discriminator

For the historical warm Ecom shape, when exact byte equality and compatible budget policy are proven:

```text
artifact occurrences = 7
physical portable decodes = 3
native/package-set compositions = unchanged and per receiving plan
```

Report retained bytes, bytes compared/hashed and budget fallbacks; reject a cache whose deep clones erase the decode saving.
