# Risks, failure modes, and stop conditions

## R1 — Static Int mistaken for immediate Int

Failure: compiler emits unconditional machine-int operation for a value that may be LargeInt.

Mitigation: semantic domain and fast representation shape are separate. First Int lane uses `TryRuntimeIntrinsic` and misses on LargeInt.

## R2 — Operation inferred from selector spelling

Failure: user-defined `+(_)` or `size` gets builtin semantics.

Mitigation: exact CallableId -> registry binding only.

## R3 — NativeIntrinsicId overloaded

Failure: existing semantic/control intrinsic metadata becomes conflated with performance execution metadata.

Mitigation: separate `runtime_intrinsic` field and `RuntimeIntrinsicOperation`.

## R4 — Two-dispatch fast path

Failure: guard instruction + intrinsic instruction erodes gains for trivial kernels.

Mitigation: fused `TryRuntimeIntrinsic` guard + kernel opcode.

## R5 — Duplicate numeric semantics

Failure: bytecode handler reimplements overflow, modulo, NaN or resource-limit laws.

Mitigation: factor canonical helper and call from both ordinary primitive and intrinsic.

## R6 — Hidden Unsupported behavior skipped

Failure: intrinsic returns a result where canonical method would privately decline.

Mitigation: require `ProvenNever` or explicit total-on-fast-shape certificate.

## R7 — Checked/intercepted boundary skipped

Failure: direct kernel bypasses language-visible contracts/interception.

Mitigation: first eligibility excludes those sites.

## R8 — Artifact trusts compiler too much

Failure: hostile artifact forges operation/callable mapping.

Mitigation: formal admission validates stable callable + native anchor + operation + shape.

## R9 — Native catalog changes under old artifact

Failure: same callable/signature now maps to different kernel.

Mitigation: runtime intrinsic metadata participates in native catalog fingerprint/native executable ABI digest.

## R10 — ABI/schema numbers collide with concurrent work

Mitigation: V33/V19 and tags 157/158 are reservations against current HEAD only. Recheck immediately before implementation and append next free numbers if consumed.

## R11 — Semantic pool bloat

Failure: every trivial call adds a heavy site row.

Mitigation:

- add sites only for emitted intrinsic instructions;
- keep first site compact;
- deduplicate identical immutable sites within one chunk only if measured worthwhile;
- do not store selector strings.

## R12 — Runtime operation match becomes new hot dispatch

Failure: generic intrinsic handler's operation switch becomes expensive.

Mitigation: first measure. A Rust enum match over a compact operation ID is expected to be cheaper than method dispatch. If it becomes material, add hottest operation superinstructions without changing semantic/site identity.

## R13 — Current-world semantics frozen accidentally

Failure: later virtual/current-world intrinsic caches retain an old method.

Mitigation: first implementation supports only exact callable authority. Future live authority must miss on generation mismatch and never resolve hierarchy inside the fast opcode.

## R14 — Source-wrapper certificate becomes a hidden inliner

Failure: hand-maintained wrapper catalog grows into a parallel optimizer.

Mitigation: certify only tiny canonical wrappers with exact fingerprints; move general source optimization to a real inliner.

## R15 — Kernel allocates/GCs with incorrect rooting

Failure: overflow or collection mutation intrinsic violates root discipline.

Mitigation: use existing canonical helper and preserve legal GC/safepoint/root assumptions. Do not invent allocation inside the handler.

## Stop conditions

Pause expansion when:

- no measured hot exact sites exist;
- first intrinsic does not reduce structural work;
- artifact complexity outweighs measured benefit;
- most cost has moved elsewhere after RTO-002/RTO-004;
- semantic proof requires broad new language rules merely to enable an optimization.

The optimization program is subordinate to semantic correctness.
